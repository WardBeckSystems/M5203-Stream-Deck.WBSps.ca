/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face of the STREAM DECK rack (CONTROL → STREAM DECK).
 *
 * Why: the user asked for it (user, 2026-12-12: "a panel that is page 1 … modules 2 buttons wide … 4 tall a little
 * screen and a knob", "make one of each and then make an editor … a bunch of pages with a scroll wheel like the
 * presets in the logic", "there will need to be a PUSH TO STREAM DECK"). This file draws the rack and sends the
 * user's clicks. deck.ts holds the state.
 *
 * The rack is ten modules wide: PAGES, then the page as the Stream Deck + XL has it, 9 keys across and 4 down. That is
 * four modules two keys wide and one module one key wide. Each module has its small screen and knob (the narrow module
 * has two: knobs 5 and 6).
 *
 * PAGES:
 * - The list: five pages on each screen; the page shown is green. Click a page to show it (with EDIT on: to rename it).
 * - The wheel: the M475A's wheel, as on the M5200: one page for each detent.
 * - EDIT: when on, a click on a key or knob binds it (a parameter of a module, how it acts, its label). It does not press it.
 * - NEW · `DEL`: adds a blank page after this page · deletes this page (it asks first).
 * - PUSH TO STREAM DECK: sends the pages to the device (USB (Universal Serial Bus), driven by the Tap). The lamp is green while the device runs them.
 *
 * A key: its label on a small screen, green with a glow while the control that it drives is on.
 * A knob: a turn moves its number one step for each detent; a click sets it to its home. The screen above it shows
 * its name and value.
 *
 * Used by: the XTM's (Ward-Beck XTM console) src/app.ts (StreamDeckView).
 */

import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { dotName, twoLines } from '../../src/views/xtm/lib/dot-name';
import { openDotMenu, dotMenuOpenFrom, closeDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { openDotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { wheelArt } from '../../src/modules/wheel-art';
import { knobDrag, wheelNotches } from '../../src/modules/knob-drag';
import { deck, blank, COLUMNS, ROWS, type DeckKey, type DeckKnob, type DeckPage, type ParameterInformation } from './deck';

/** Escapes text for HTML (HyperText Markup Language). Why: labels and paths go into innerHTML. */
const escapeHtml = (text: unknown): string =>
  String(text ?? '').replace(/[&<>"]/g, (character) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[character]!));
/** The page's modules: the first column, the width (4 × 2 + 1 = the device's 9 columns) and the knobs. Why: the layout of the device. */
const MODULES: { column: number; width: number; knobs: number[] }[] = [
  { column: 0, width: 2, knobs: [0] }, { column: 2, width: 2, knobs: [1] }, { column: 4, width: 2, knobs: [2] }, { column: 6, width: 2, knobs: [3] }, { column: 8, width: 1, knobs: [4, 5] },
];
/** The model number on each face (the words at the foot tell them apart). Why: hold it for the module's board. */
const MODEL = 'M5203';
/** The pages on each screen of the list. Why: the list's height. */
const LIST = 5;
/** The characters on each line of a key. Why: the key's width. */
const KEY_COLUMNS = 5;
/** The degrees of one detent of the PAGES wheel. Why: one page for each detent. */
const DETENT = 36;
/** The LEDs round the wheel. Why: the same number as the M475A wheel drawing. */
const LEDS = 25;
/** Gives the index of the key at column c, row r. Why: the keys are kept row by row. */
const at = (column: number, row: number) => row * COLUMNS + column;

/** Gives a value as the knob's screen shows it (with its unit). Why: the screen has few characters. */
function shownValue(value: unknown, parameter?: ParameterInformation): string {
  if (typeof value === 'number') {
    const unit = parameter?.unit ? ` ${parameter.unit}` : '';
    const decimals = Math.abs(value) >= 100 ? 0 : Math.abs(value) >= 10 ? 1 : 2;
    return `${value.toFixed(decimals)}${unit}`.toUpperCase();
  }
  if (typeof value === 'boolean') return value ? 'ON' : 'OFF';
  return value === null || value === undefined ? '--' : String(value).toUpperCase();
}

/**
 * The STREAM DECK rack's view: it draws PAGES and the five deck modules and handles the clicks, the wheel and the knobs.
 *
 * Why: src/app.ts makes one view for the rack's element.
 */
export class StreamDeckView {
  private edit = false;
  private spin = 0;
  private listTop = 0;
  private held = new Set<number>();

  constructor(private element: HTMLElement) {}

  /** Connects the view to the state and the events, and draws it. Why: one call gives a rack that is ready. */
  build(): this {
    deck.onChange(() => this.render());
    deck.onValues(() => this.paintValues());
    deck.watch(this.element);
    this.render();
    this.element.addEventListener('click', (event) => this.click(event));
    this.element.addEventListener('pointerdown', (event) => this.down(event));
    this.element.addEventListener('pointerup', (event) => this.up(event));
    this.element.addEventListener('pointercancel', (event) => this.up(event));
    this.element.addEventListener('keydown', (event) => { if ((event.key === 'Enter' || event.key === ' ') && (event.target as HTMLElement).matches('[role="button"]')) this.click(event); });
    registerApiHover((element) => this.apiOf(element));
    return this;
  }

  /** The page shown (a blank page when there is none). Why: each draw reads it. */
  private get page(): DeckPage { return deck.reply.pages[deck.reply.page] ?? blank('PAGE 1'); }

  /** Draws the whole rack again. Why: the pages, the page shown or EDIT changed. Not while a menu or keyboard is open. */
  private render(): void {
    if (document.querySelector('.dm-menu, .dm-kbd')) return;
    const on = deck.online;
    const idle = on ? '' : ' ir-idle';
    const page = this.page;
    // The list keeps the page shown in view.
    if (deck.reply.page < this.listTop || deck.reply.page >= this.listTop + LIST) this.listTop = Math.floor(deck.reply.page / LIST) * LIST;
    const rows = Array.from({ length: LIST }, (_, rowIndex) => {
      const pageIndex = this.listTop + rowIndex, listedPage = deck.reply.pages[pageIndex];
      if (!listedPage) return `<div class="sd-pg sd-pg-empty">${dotName(' ', 8, '', 'red')}</div>`;
      const isCurrent = pageIndex === deck.reply.page;
      return `<div class="sd-pg${isCurrent ? ' on' : ''}" data-sd-page="${pageIndex}" role="button" tabindex="0" title="${escapeHtml(`${pageIndex + 1}: ${listedPage.name}${this.edit ? ' (click to rename)' : ''}`)}">${dotName(listedPage.name, 8, '', isCurrent ? 'green' : 'red')}</div>`;
    }).join('');
    const device = deck.reply.device;
    const pushLamp = device.found && device.pushed ? ' lit' : device.error ? ' bad' : '';
    const pushTitle = device.found && device.pushed ? `driving the ${device.kind} ${device.serial}` : device.error || 'Push the pages onto the Stream Deck plugged into this computer';
    const pages = `<section class="wbs-mod ir-mod sd-mod sd-pages" data-card="Stream Deck Pages" aria-label="STREAM DECK pages">
      <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${MODEL}</span></div>
      <div class="wbs-mod-grp${idle}" data-title="PAGES"><div class="sd-list">${rows}</div></div>
      <div class="sd-wheel lg-wheel" role="slider" tabindex="0" aria-label="Pages: a page a detent" aria-valuemin="1" aria-valuemax="${deck.reply.pages.length}" aria-valuenow="${deck.reply.page + 1}">${wheelArt('sdWheel')}</div>
      <div class="wbs-mod-grp${idle}"><div class="wbs-keys" style="--wbs-keys:1">
        <button type="button" class="wbs-key${this.edit ? ' active' : ''}" data-sd="edit" aria-pressed="${this.edit}" title="${this.edit ? 'Editing: a key or knob clicked is bound, not pressed. Press to finish' : 'Edit the page: bind its keys and knobs to any control'}">EDIT</button>
      </div><div class="wbs-keys" style="--wbs-keys:2">
        <button type="button" class="wbs-key" data-sd="new" title="A blank page after this one">NEW</button>
        <button type="button" class="wbs-key" data-sd="del" title="Delete this page (asks first)"${deck.reply.pages.length < 2 ? ' disabled' : ''}>DEL</button>
      </div></div>
      <div class="wbs-mod-grp${idle}" data-title="DEVICE"><div class="sd-push-row"><i class="sd-lamp${pushLamp}" title="${escapeHtml(pushTitle)}"></i>
        <button type="button" class="wbs-key sd-push${device.pushed ? ' active' : ''}" data-sd="push" title="${escapeHtml(pushTitle)}">PUSH TO STREAM DECK</button></div></div>
      <div class="wbs-mod-does">PAGES</div>
    </section>`;
    const mods = MODULES.map((deckModule, moduleIndex) => {
      const keys: string[] = [];
      for (let row = 0; row < ROWS; row++) for (let column = deckModule.column; column < deckModule.column + deckModule.width; column++) keys.push(this.keyHtml(at(column, row), page.keys[at(column, row)] ?? null));
      const knobs = deckModule.knobs.map((knobIndex) => this.knobHtml(knobIndex, page.knobs[knobIndex] ?? null, deckModule.width)).join('');
      return `<section class="wbs-mod ir-mod sd-mod sd-deck${this.edit ? ' sd-editing' : ''}" data-card="Stream Deck Keys" data-rack-units="${deckModule.width}" style="--rack-units:${deckModule.width}" aria-label="STREAM DECK columns ${deckModule.column + 1}${deckModule.width > 1 ? `-${deckModule.column + deckModule.width}` : ''}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span>${MODEL}</span></div>
        <div class="wbs-mod-grp${idle}"><div class="sd-keys" style="--sd-cols:${deckModule.width}">${keys.join('')}</div></div>
        ${knobs}
        <div class="wbs-mod-does">${escapeHtml(moduleIndex === 0 ? page.name : `${deckModule.column + 1}${deckModule.width > 1 ? `·${deckModule.column + deckModule.width}` : ''}`)}</div>
      </section>`;
    }).join('');
    this.element.innerHTML = `<div class="wbs-bay ir-bay sd-bay">${pages}${mods}</div>`;
    this.wheel(this.element.querySelector<HTMLElement>('.sd-wheel')!);
    this.paintWheel();
    this.paintValues();
  }

  /** Gives the HTML of one key (red and green ink; CSS (Cascading Style Sheets) shows one). Why: render draws 36 keys. */
  private keyHtml(keyIndex: number, key: DeckKey | null): string {
    const lines = key ? twoLines(key.label || key.path, KEY_COLUMNS) : ['', ''];
    const title = key ? `${key.label}: ${key.path} (${key.mode})${this.edit ? ', click to bind' : ''}` : this.edit ? 'Empty: click to bind' : 'Empty';
    return `<button type="button" class="sd-key${key ? '' : ' sd-empty'}" data-sd-key="${keyIndex}" title="${escapeHtml(title)}">
      <span class="sd-ink sd-r">${lines.map((line) => dotName(line || ' ', KEY_COLUMNS, '', 'red')).join('')}</span>
      <span class="sd-ink sd-g">${lines.map((line) => dotName(line || ' ', KEY_COLUMNS, '', 'green')).join('')}</span></button>`;
  }

  /** Gives the HTML of one knob with its screen. Why: render draws 6 knobs. */
  private knobHtml(knobIndex: number, knob: DeckKnob | null, width: number): string {
    const columns = width * 8;
    return `<div class="wbs-mod-grp sd-knob-grp${deck.online ? '' : ' ir-idle'}" data-title="KNOB ${knobIndex + 1}">
      <div class="sd-screen" data-sd-screen="${knobIndex}" data-cols="${columns}">${dotName(knob ? knob.label : 'NONE', columns, '', 'yellow')}<span class="sd-val">${dotName('--', columns, '', 'red')}</span></div>
      <div class="sd-knob" data-sd-knob="${knobIndex}" role="slider" tabindex="0" aria-label="${escapeHtml(knob ? knob.label : `knob ${knobIndex + 1}`)}" title="${escapeHtml(knob ? `${knob.label}: ${knob.path}. Turn it; click it${knob.home !== undefined ? ` for ${knob.home}` : ''}${this.edit ? ' (EDIT: click to bind)' : ''}` : this.edit ? 'Empty: click to bind' : 'Empty')}">${wheelArt(`sdKnob${knobIndex}`)}</div>
    </div>`;
  }

  /** Paints the lit keys and the knobs' values. Why: each poll changes them; a full redraw is not necessary. */
  private paintValues(): void {
    const values = deck.values;
    this.element.querySelectorAll<HTMLElement>('[data-sd-key]').forEach((button) => {
      const keyIndex = +button.dataset.sdKey!;
      button.classList.toggle('lit', !!values && values.page === deck.reply.page && !!values.keys[keyIndex]?.lit);
      button.classList.toggle('held', this.held.has(keyIndex));
    });
    this.element.querySelectorAll<HTMLElement>('[data-sd-screen]').forEach((screen) => {
      const knobIndex = +screen.dataset.sdScreen!, knob = this.page.knobs[knobIndex];
      const valueElement = screen.querySelector('.sd-val');
      const parameter = knob ? deck.parameters?.find((candidate) => candidate.path === knob.path) : undefined;
      const text = knob && values && values.page === deck.reply.page ? shownValue(values.knobs[knobIndex]?.value, parameter) : '--';
      const columns = +(screen.dataset.cols ?? 8);
      if (valueElement && valueElement.getAttribute('data-v') !== text) { valueElement.setAttribute('data-v', text); valueElement.innerHTML = dotName(text, columns, '', knob ? 'green' : 'red'); }
    });
  }

  /** Turns the wheel's rotor and lights its LEDs to the page shown. Why: the wheel shows where the page is in the list. */
  private paintWheel(): void {
    const wheelElement = this.element.querySelector<HTMLElement>('.sd-wheel');
    if (!wheelElement) return;
    wheelElement.querySelector('.wr-hp-rotor')?.setAttribute('transform', `rotate(${(this.spin % 360).toFixed(1)})`);
    const pageCount = deck.reply.pages.length;
    const lit = pageCount < 2 ? LEDS - 1 : Math.round((deck.reply.page / (pageCount - 1)) * (LEDS - 1));
    wheelElement.querySelectorAll('.wr-hp-leds circle').forEach((led, ledIndex) => led.classList.toggle('lit', ledIndex <= lit));
  }

  /**
   * Connects the PAGES wheel and the knobs: a drag up / down (the drag law, src/modules/knob-drag.ts), a notch of the
   * mouse wheel, or the arrow keys.
   *
   * Why: the wheel changes the page (one page for each detent); a knob moves one step for each detent.
   */
  private wheel(wheelElement: HTMLElement): void {
    const turn = (detents: number) => {
      const to = Math.min(Math.max(0, deck.reply.page + detents), deck.reply.pages.length - 1);
      if (to !== deck.reply.page) { deck.reply.page = to; deck.post({ page: to }); this.render(); }
    };
    let notch = 0;
    wheelElement.addEventListener('wheel', (wheelEvent) => {
      wheelEvent.preventDefault();
      notch += wheelEvent.deltaMode ? wheelEvent.deltaY * 40 : wheelEvent.deltaY;
      while (Math.abs(notch) >= 100) { const direction = Math.sign(notch); notch -= direction * 100; this.spin += direction * DETENT; turn(direction); }
      this.paintWheel();
    }, { passive: false });
    // The drag law (src/modules/knob-drag.ts): a detent for each 24 pixels up (clockwise: the next page) or down.
    wheelElement.addEventListener('pointerdown', (pointerEvent) => {
      pointerEvent.stopPropagation();
      if (pointerEvent.button > 0) return;
      knobDrag(pointerEvent, wheelElement, { steps: Infinity, from: 0, to: (_step, detents) => { this.spin += detents * DETENT; turn(detents); this.paintWheel(); } });
    });
    wheelElement.addEventListener('keydown', (keyEvent) => {
      const detents = ({ ArrowDown: 1, ArrowRight: 1, PageDown: 1, ArrowUp: -1, ArrowLeft: -1, PageUp: -1 } as Record<string, number>)[keyEvent.key];
      if (!detents) return;
      keyEvent.preventDefault(); this.spin += detents * DETENT; turn(detents); this.paintWheel();
    });
    // The knobs: a notch of the mouse wheel or a drag up / down, one step for each detent.
    this.element.querySelectorAll<HTMLElement>('[data-sd-knob]').forEach((knobElement) => {
      const knobIndex = +knobElement.dataset.sdKnob!;
      let moved = false, rotation = 0;
      const rotor = () => knobElement.querySelector('.wr-hp-rotor')?.setAttribute('transform', `rotate(${(rotation % 360).toFixed(1)})`);
      const step = (detents: number) => { if (!this.edit) deck.post({ turn: { knob: knobIndex, by: detents } }); };
      knobElement.addEventListener('wheel', (wheelEvent) => {
        wheelEvent.preventDefault();
        const detents = wheelNotches(wheelEvent); // a notch a step, up = clockwise (the drag law)
        if (!detents) return;
        rotation += detents * 15; step(detents); rotor();
      }, { passive: false });
      // The drag law: a step for each 24 pixels up (clockwise) or down; a tap is a click (its home).
      knobElement.addEventListener('pointerdown', (pointerEvent) => {
        pointerEvent.stopPropagation();
        if (pointerEvent.button > 0) return;
        moved = false;
        knobDrag(pointerEvent, knobElement, { steps: Infinity, from: 0, to: (_step, detents) => { moved = true; rotation += detents * 15; step(detents); rotor(); } });
      });
      knobElement.addEventListener('pointerup', (pointerEvent) => { pointerEvent.stopPropagation(); if (moved) pointerEvent.preventDefault(); knobElement.dataset.moved = moved ? '1' : ''; });
    });
  }

  /** A key pressed: POST press down. Why: MOMENTARY keys are on while held. */
  private down(pointerEvent: PointerEvent): void {
    const button = (pointerEvent.target as HTMLElement).closest<HTMLElement>('[data-sd-key]');
    if (!button || this.edit || !deck.online) return;
    const keyIndex = +button.dataset.sdKey!;
    if (!this.page.keys[keyIndex]) return;
    this.held.add(keyIndex);
    button.setPointerCapture(pointerEvent.pointerId);
    deck.post({ press: { key: keyIndex, down: true } });
    this.paintValues();
  }

  /** A key released: POST press up. Why: MOMENTARY keys go off when released. */
  private up(pointerEvent: PointerEvent): void {
    const button = (pointerEvent.target as HTMLElement).closest<HTMLElement>('[data-sd-key]');
    if (!button) return;
    const keyIndex = +button.dataset.sdKey!;
    if (!this.held.delete(keyIndex)) return;
    deck.post({ press: { key: keyIndex, down: false } });
    this.paintValues();
  }

  /** Handles a click: EDIT, PUSH, NEW, `DEL`, a page, or a key or knob (bind with EDIT, else push the knob home). Why: one listener for the rack. */
  private click(event: Event): void {
    const target = event.target as HTMLElement;
    if (!deck.online) return;
    const action = target.closest<HTMLElement>('[data-sd]')?.dataset.sd;
    if (action === 'edit') { this.edit = !this.edit; this.render(); return; }
    if (action === 'push') { deck.post({ push: true }); return; }
    if (action === 'new') {
      const pages = [...deck.reply.pages];
      pages.splice(deck.reply.page + 1, 0, blank(`PAGE ${pages.length + 1}`));
      deck.savePages(pages);
      deck.post({ page: deck.reply.page + 1 });
      return;
    }
    if (action === 'del') {
      const deleteButton = target.closest<HTMLElement>('[data-sd]')!;
      if (dotMenuOpenFrom(deleteButton)) { closeDotMenu(); return; }
      openDotMenu(deleteButton, [{ value: '', label: 'KEEP IT' }, { value: 'yes', label: `DELETE ${this.page.name}` }], '', (choice) => {
        if (choice !== 'yes' || deck.reply.pages.length < 2) return;
        const pages = deck.reply.pages.filter((_, pageIndex) => pageIndex !== deck.reply.page);
        deck.savePages(pages);
      }, undefined, 'delete the page');
      return;
    }
    const pageItem = target.closest<HTMLElement>('[data-sd-page]');
    if (pageItem) {
      const pageIndex = +pageItem.dataset.sdPage!;
      if (this.edit && pageIndex === deck.reply.page) {
        openDotKeyboard({ title: 'PAGE NAME', value: this.page.name, max: 16, done: (name) => this.change((page) => { page.name = name || page.name; }) });
        return;
      }
      deck.reply.page = pageIndex; deck.post({ page: pageIndex }); this.render();
      return;
    }
    const key = target.closest<HTMLElement>('[data-sd-key]');
    if (key && this.edit) { void this.bindKey(key, +key.dataset.sdKey!); return; }
    const knob = target.closest<HTMLElement>('[data-sd-knob]');
    if (knob) {
      const knobIndex = +knob.dataset.sdKnob!;
      if (this.edit) { void this.bindKnob(knob, knobIndex); return; }
      if (!knob.dataset.moved) deck.post({ turn: { knob: knobIndex, push: true } });
    }
  }

  /** Changes the page shown with `f` and saves all pages. Why: each edit of the page. */
  private change(apply: (page: DeckPage) => void): void {
    const pages: DeckPage[] = JSON.parse(JSON.stringify(deck.reply.pages));
    const page = pages[deck.reply.page];
    if (!page) return;
    apply(page);
    deck.savePages(pages);
  }

  /** EDIT: opens the menus to pick a module, then one of its parameters of the given kinds. Why: bindKey and bindKnob use it. */
  private async pick(anchor: HTMLElement, kinds: string[], title: string, done: (parameter: ParameterInformation | null) => void): Promise<void> {
    if (dotMenuOpenFrom(anchor)) { closeDotMenu(); return; }
    const all = (await deck.loadParameters()).filter((parameter) => kinds.includes(parameter.kind));
    const mods = [...new Set(all.map((parameter) => parameter.module))].sort();
    openDotMenu(anchor, [{ value: '', label: 'CLEAR' }, ...mods.map((moduleName) => ({ value: moduleName, label: moduleName.toUpperCase(), title: `${all.filter((parameter) => parameter.module === moduleName).length} controls` }))], '', (moduleName) => {
      if (!moduleName) { done(null); return; }
      const list: DotChoice[] = all.filter((parameter) => parameter.module === moduleName).map((parameter) => ({ value: parameter.path, label: parameter.label, title: `${parameter.path} (${parameter.kind})` }));
      requestAnimationFrame(() => openDotMenu(anchor, list, '', (path) => done(all.find((parameter) => parameter.path === path) ?? null), undefined, `${title}: ${moduleName}`));
    }, undefined, title);
  }

  /** EDIT: binds key `i`: a parameter, then how it acts (or the value it sets), then its label. Why: the editor of a key. */
  private async bindKey(anchor: HTMLElement, keyIndex: number): Promise<void> {
    await this.pick(anchor, ['bool', 'action', 'enum'], `KEY ${keyIndex + 1}`, (parameter) => {
      if (!parameter) { this.change((page) => { page.keys[keyIndex] = null; }); return; }
      const label = (parameter.label.split(' · ').pop() ?? parameter.label).slice(0, 12);
      const finish = (mode: DeckKey['mode'], value?: unknown) =>
        openDotKeyboard({ title: `KEY ${keyIndex + 1} LABEL`, value: label, max: 12, done: (typed) => this.change((page) => { page.keys[keyIndex] = { label: typed || label, path: parameter.path, mode, ...(value !== undefined ? { value } : {}) }; }) });
      requestAnimationFrame(() => {
        if (parameter.kind === 'action') { finish('action'); return; }
        if (parameter.kind === 'enum') {
          openDotMenu(anchor, (parameter.options ?? []).map((option) => ({ value: option, label: option.toUpperCase() })), '', (option) => finish('set', option), undefined, 'the value it sets');
          return;
        }
        openDotMenu(anchor, [{ value: 'latch', label: 'LATCH', title: 'each press flips it' }, { value: 'momentary', label: 'MOMENTARY', title: 'on while held' }], 'latch',
          (chosen) => finish(chosen as DeckKey['mode']), undefined, 'how it acts');
      });
    });
  }

  /** EDIT: binds knob `i` to a number parameter, then its label. Why: the editor of a knob. */
  private async bindKnob(anchor: HTMLElement, knobIndex: number): Promise<void> {
    await this.pick(anchor, ['number'], `KNOB ${knobIndex + 1}`, (parameter) => {
      if (!parameter) { this.change((page) => { page.knobs[knobIndex] = null; }); return; }
      const label = (parameter.label.split(' · ').slice(-2).join(' ')).slice(0, 12);
      requestAnimationFrame(() => openDotKeyboard({ title: `KNOB ${knobIndex + 1} LABEL`, value: label, max: 12, done: (typed) => this.change((page) => { page.knobs[knobIndex] = { label: typed || label, path: parameter.path, scale: 1 }; }) }));
    });
  }

  /** Gives the API (Application Programming Interface) call of the control under the pointer. Why: the API hover shows how to drive each control. */
  private apiOf(element: Element): ApiTarget | null {
    if (!this.element.contains(element)) return null;
    const target = element as HTMLElement;
    const module = 'STREAM DECK', does = 'Pages of 36 keys and 6 knobs bound to any control, on screen and on the device';
    const key = target.closest<HTMLElement>('[data-sd-key]');
    if (key) {
      const keyIndex = +key.dataset.sdKey!, boundKey = this.page.keys[keyIndex];
      return { module, does, control: `KEY ${keyIndex + 1}${boundKey ? ` · ${boundKey.label}` : ''}`, value: boundKey ? boundKey.path : 'empty', range: 'down true / false', method: 'POST', path: '/api/streamdeck', body: { press: { key: keyIndex, down: true } }, read: `/api/streamdeck/values → .keys[${keyIndex}].lit` };
    }
    const knob = target.closest<HTMLElement>('[data-sd-knob]');
    if (knob) {
      const knobIndex = +knob.dataset.sdKnob!, boundKnob = this.page.knobs[knobIndex];
      return { module, does, control: `KNOB ${knobIndex + 1}${boundKnob ? ` · ${boundKnob.label}` : ''}`, value: boundKnob ? boundKnob.path : 'empty', range: 'by: detents (±)', method: 'POST', path: '/api/streamdeck', body: { turn: { knob: knobIndex, by: 1 } }, read: `/api/streamdeck/values → .knobs[${knobIndex}].value` };
    }
    if (target.closest('.sd-wheel')) return { module, does, control: 'PAGE', value: String(deck.reply.page + 1), range: `1 … ${deck.reply.pages.length}`, method: 'POST', path: '/api/streamdeck', body: { page: deck.reply.page }, read: '/api/streamdeck → .page' };
    if (target.closest('[data-sd="push"]')) return { module, does, control: 'PUSH TO STREAM DECK', value: deck.reply.device.found ? deck.reply.device.kind : 'no device', range: 'true', method: 'POST', path: '/api/streamdeck', body: { push: true }, read: '/api/streamdeck → .device' };
    return null;
  }
}

