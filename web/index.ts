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
 * - NEW · DEL: adds a blank page after this page · deletes this page (it asks first).
 * - PUSH TO STREAM DECK: sends the pages to the device (USB, driven by the Tap). The lamp is green while the device runs them.
 *
 * A key: its label on a small screen, green with a glow while the control that it drives is on.
 * A knob: a turn moves its number one step for each detent; a click sets it to its home. The screen above it shows
 * its name and value.
 *
 * Used by: the XTM's src/app.ts (StreamDeckView).
 */

import { registerApiHover, type ApiTarget } from '../../src/app/api-hover';
import { dotName, twoLines } from '../../src/views/xtm/lib/dot-name';
import { openDotMenu, dotMenuOpenFrom, closeDotMenu, type DotChoice } from '../../src/views/xtm/lib/dot-select';
import { openDotKeyboard } from '../../src/views/xtm/lib/dot-keyboard';
import { wheelArt } from '../../src/modules/wheel-art';
import { deck, blank, COLS, ROWS, type DeckKey, type DeckKnob, type DeckPage, type ParamInfo } from './deck';

/** Escapes text for HTML. Why: labels and paths go into innerHTML. */
const esc = (v: unknown): string =>
  String(v ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]!));
/** The page's modules: the first column, the width (4 × 2 + 1 = the device's 9 columns) and the knobs. Why: the layout of the device. */
const MODS: { c: number; w: number; knobs: number[] }[] = [
  { c: 0, w: 2, knobs: [0] }, { c: 2, w: 2, knobs: [1] }, { c: 4, w: 2, knobs: [2] }, { c: 6, w: 2, knobs: [3] }, { c: 8, w: 1, knobs: [4, 5] },
];
/** The pages on each screen of the list. Why: the list's height. */
const LIST = 5;
/** The characters on each line of a key. Why: the key's width. */
const KEY_COLS = 5;
/** The degrees of one detent of the PAGES wheel. Why: one page for each detent. */
const DETENT = 36;
/** The LEDs round the wheel. Why: the same number as the M475A wheel drawing. */
const LEDS = 25;
/** Gives the index of the key at column c, row r. Why: the keys are kept row by row. */
const at = (c: number, r: number) => r * COLS + c;

/** Gives a value as the knob's screen shows it (with its unit). Why: the screen has few characters. */
function shownValue(v: unknown, p?: ParamInfo): string {
  if (typeof v === 'number') {
    const unit = p?.unit ? ` ${p.unit}` : '';
    const d = Math.abs(v) >= 100 ? 0 : Math.abs(v) >= 10 ? 1 : 2;
    return `${v.toFixed(d)}${unit}`.toUpperCase();
  }
  if (typeof v === 'boolean') return v ? 'ON' : 'OFF';
  return v === null || v === undefined ? '--' : String(v).toUpperCase();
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

  constructor(private el: HTMLElement) {}

  /** Connects the view to the state and the events, and draws it. Why: one call gives a rack that is ready. */
  build(): this {
    deck.onChange(() => this.render());
    deck.onValues(() => this.paintValues());
    deck.watch(this.el);
    this.render();
    this.el.addEventListener('click', (e) => this.click(e));
    this.el.addEventListener('pointerdown', (e) => this.down(e));
    this.el.addEventListener('pointerup', (e) => this.up(e));
    this.el.addEventListener('pointercancel', (e) => this.up(e));
    this.el.addEventListener('keydown', (e) => { if ((e.key === 'Enter' || e.key === ' ') && (e.target as HTMLElement).matches('[role="button"]')) this.click(e); });
    registerApiHover((el) => this.apiOf(el));
    return this;
  }

  /** The page shown (a blank page when there is none). Why: each draw reads it. */
  private get page(): DeckPage { return deck.d.pages[deck.d.page] ?? blank('PAGE 1'); }

  /** Draws the whole rack again. Why: the pages, the page shown or EDIT changed. Not while a menu or keyboard is open. */
  private render(): void {
    if (document.querySelector('.dm-menu, .dm-kbd')) return;
    const on = deck.online;
    const idle = on ? '' : ' ir-idle';
    const p = this.page;
    // The list keeps the page shown in view.
    if (deck.d.page < this.listTop || deck.d.page >= this.listTop + LIST) this.listTop = Math.floor(deck.d.page / LIST) * LIST;
    const rows = Array.from({ length: LIST }, (_, i) => {
      const n = this.listTop + i, pg = deck.d.pages[n];
      if (!pg) return `<div class="sd-pg sd-pg-empty">${dotName(' ', 8, '', 'red')}</div>`;
      const cur = n === deck.d.page;
      return `<div class="sd-pg${cur ? ' on' : ''}" data-sd-page="${n}" role="button" tabindex="0" title="${esc(`${n + 1}: ${pg.name}${this.edit ? ' (click to rename)' : ''}`)}">${dotName(pg.name, 8, '', cur ? 'green' : 'red')}</div>`;
    }).join('');
    const dev = deck.d.device;
    const pushLamp = dev.found && dev.pushed ? ' lit' : dev.error ? ' bad' : '';
    const pushTitle = dev.found && dev.pushed ? `driving the ${dev.kind} ${dev.serial}` : dev.error || 'Push the pages onto the Stream Deck plugged into this computer';
    const pages = `<section class="wbs-mod ir-mod sd-mod sd-pages" aria-label="STREAM DECK pages">
      <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span></span></div>
      <div class="wbs-mod-grp${idle}" data-title="PAGES"><div class="sd-list">${rows}</div></div>
      <div class="sd-wheel lg-wheel" role="slider" tabindex="0" aria-label="Pages: a page a detent" aria-valuemin="1" aria-valuemax="${deck.d.pages.length}" aria-valuenow="${deck.d.page + 1}">${wheelArt('sdWheel')}</div>
      <div class="wbs-mod-grp${idle}"><div class="wbs-keys" style="--wbs-keys:1">
        <button type="button" class="wbs-key${this.edit ? ' active' : ''}" data-sd="edit" aria-pressed="${this.edit}" title="${this.edit ? 'Editing: a key or knob clicked is bound, not pressed. Press to finish' : 'Edit the page: bind its keys and knobs to any control'}">EDIT</button>
      </div><div class="wbs-keys" style="--wbs-keys:2">
        <button type="button" class="wbs-key" data-sd="new" title="A blank page after this one">NEW</button>
        <button type="button" class="wbs-key" data-sd="del" title="Delete this page (asks first)"${deck.d.pages.length < 2 ? ' disabled' : ''}>DEL</button>
      </div></div>
      <div class="wbs-mod-grp${idle}" data-title="DEVICE"><div class="sd-push-row"><i class="sd-lamp${pushLamp}" title="${esc(pushTitle)}"></i>
        <button type="button" class="wbs-key sd-push${dev.pushed ? ' active' : ''}" data-sd="push" title="${esc(pushTitle)}">PUSH TO STREAM DECK</button></div></div>
      <div class="wbs-mod-does">PAGES</div>
    </section>`;
    const mods = MODS.map((m, k) => {
      const keys: string[] = [];
      for (let r = 0; r < ROWS; r++) for (let c = m.c; c < m.c + m.w; c++) keys.push(this.keyHtml(at(c, r), p.keys[at(c, r)] ?? null));
      const knobs = m.knobs.map((i) => this.knobHtml(i, p.knobs[i] ?? null, m.w)).join('');
      return `<section class="wbs-mod ir-mod sd-mod sd-deck${this.edit ? ' sd-editing' : ''}" data-rack-units="${m.w}" style="--rack-units:${m.w}" aria-label="STREAM DECK columns ${m.c + 1}${m.w > 1 ? `-${m.c + m.w}` : ''}">
        <div class="wbs-mod-top"><span>WBS</span><i class="wbs-screw"></i><span></span></div>
        <div class="wbs-mod-grp${idle}"><div class="sd-keys" style="--sd-cols:${m.w}">${keys.join('')}</div></div>
        ${knobs}
        <div class="wbs-mod-does">${esc(k === 0 ? p.name : `${m.c + 1}${m.w > 1 ? `·${m.c + m.w}` : ''}`)}</div>
      </section>`;
    }).join('');
    this.el.innerHTML = `<div class="wbs-bay ir-bay sd-bay">${pages}${mods}</div>`;
    this.wheel(this.el.querySelector<HTMLElement>('.sd-wheel')!);
    this.paintWheel();
    this.paintValues();
  }

  /** Gives the HTML of one key (red and green ink; CSS shows one). Why: render draws 36 keys. */
  private keyHtml(i: number, k: DeckKey | null): string {
    const lines = k ? twoLines(k.label || k.path, KEY_COLS) : ['', ''];
    const title = k ? `${k.label}: ${k.path} (${k.mode})${this.edit ? ', click to bind' : ''}` : this.edit ? 'Empty: click to bind' : 'Empty';
    return `<button type="button" class="sd-key${k ? '' : ' sd-empty'}" data-sd-key="${i}" title="${esc(title)}">
      <span class="sd-ink sd-r">${lines.map((t) => dotName(t || ' ', KEY_COLS, '', 'red')).join('')}</span>
      <span class="sd-ink sd-g">${lines.map((t) => dotName(t || ' ', KEY_COLS, '', 'green')).join('')}</span></button>`;
  }

  /** Gives the HTML of one knob with its screen. Why: render draws 6 knobs. */
  private knobHtml(i: number, k: DeckKnob | null, w: number): string {
    const cols = w * 8;
    return `<div class="wbs-mod-grp sd-knob-grp${deck.online ? '' : ' ir-idle'}" data-title="KNOB ${i + 1}">
      <div class="sd-screen" data-sd-screen="${i}" data-cols="${cols}">${dotName(k ? k.label : 'NONE', cols, '', 'yellow')}<span class="sd-val">${dotName('--', cols, '', 'red')}</span></div>
      <div class="sd-knob" data-sd-knob="${i}" role="slider" tabindex="0" aria-label="${esc(k ? k.label : `knob ${i + 1}`)}" title="${esc(k ? `${k.label}: ${k.path}. Turn it; click it${k.home !== undefined ? ` for ${k.home}` : ''}${this.edit ? ' (EDIT: click to bind)' : ''}` : this.edit ? 'Empty: click to bind' : 'Empty')}">${wheelArt(`sdKnob${i}`)}</div>
    </div>`;
  }

  /** Paints the lit keys and the knobs' values. Why: each poll changes them; a full redraw is not necessary. */
  private paintValues(): void {
    const v = deck.v;
    this.el.querySelectorAll<HTMLElement>('[data-sd-key]').forEach((b) => {
      const i = +b.dataset.sdKey!;
      b.classList.toggle('lit', !!v && v.page === deck.d.page && !!v.keys[i]?.lit);
      b.classList.toggle('held', this.held.has(i));
    });
    this.el.querySelectorAll<HTMLElement>('[data-sd-screen]').forEach((s) => {
      const i = +s.dataset.sdScreen!, k = this.page.knobs[i];
      const val = s.querySelector('.sd-val');
      const p = k ? deck.params?.find((x) => x.path === k.path) : undefined;
      const txt = k && v && v.page === deck.d.page ? shownValue(v.knobs[i]?.value, p) : '--';
      const cols = +(s.dataset.cols ?? 8);
      if (val && val.getAttribute('data-v') !== txt) { val.setAttribute('data-v', txt); val.innerHTML = dotName(txt, cols, '', k ? 'green' : 'red'); }
    });
  }

  /** Turns the wheel's rotor and lights its LEDs to the page shown. Why: the wheel shows where the page is in the list. */
  private paintWheel(): void {
    const w = this.el.querySelector<HTMLElement>('.sd-wheel');
    if (!w) return;
    w.querySelector('.wr-hp-rotor')?.setAttribute('transform', `rotate(${(this.spin % 360).toFixed(1)})`);
    const n = deck.d.pages.length;
    const lit = n < 2 ? LEDS - 1 : Math.round((deck.d.page / (n - 1)) * (LEDS - 1));
    w.querySelectorAll('.wr-hp-leds circle').forEach((c, i) => c.classList.toggle('lit', i <= lit));
  }

  /**
   * Connects the PAGES wheel and the knobs: a drag round, a notch of the mouse wheel, or the arrow keys.
   *
   * Why: the wheel changes the page (one page for each detent); a knob moves one step for each detent.
   */
  private wheel(w: HTMLElement): void {
    const turn = (d: number) => {
      const to = Math.min(Math.max(0, deck.d.page + d), deck.d.pages.length - 1);
      if (to !== deck.d.page) { deck.d.page = to; deck.post({ page: to }); this.render(); }
    };
    let notch = 0;
    w.addEventListener('wheel', (e) => {
      e.preventDefault();
      notch += e.deltaMode ? e.deltaY * 40 : e.deltaY;
      while (Math.abs(notch) >= 100) { const d = Math.sign(notch); notch -= d * 100; this.spin += d * DETENT; turn(d); }
      this.paintWheel();
    }, { passive: false });
    let last: number | null = null, acc = 0;
    const angle = (e: PointerEvent) => { const r = w.getBoundingClientRect(); return (Math.atan2(e.clientY - (r.top + r.height / 2), e.clientX - (r.left + r.width / 2)) * 180) / Math.PI; };
    w.addEventListener('pointerdown', (e) => { e.stopPropagation(); last = angle(e); acc = 0; w.setPointerCapture(e.pointerId); });
    w.addEventListener('pointermove', (e) => {
      if (last === null) return;
      const a = angle(e);
      let d = a - last;
      if (d > 180) d -= 360; else if (d < -180) d += 360;
      last = a; this.spin += d; acc += d;
      while (Math.abs(acc) >= DETENT) { const s = Math.sign(acc); acc -= s * DETENT; turn(s); }
      this.paintWheel();
    });
    const end = (e: Event) => { e.stopPropagation(); last = null; };
    w.addEventListener('pointerup', end);
    w.addEventListener('pointercancel', end);
    w.addEventListener('keydown', (e) => {
      const d = ({ ArrowDown: 1, ArrowRight: 1, PageDown: 1, ArrowUp: -1, ArrowLeft: -1, PageUp: -1 } as Record<string, number>)[e.key];
      if (!d) return;
      e.preventDefault(); this.spin += d * DETENT; turn(d); this.paintWheel();
    });
    // The knobs: a notch of the mouse wheel or a drag round, one step for each detent.
    this.el.querySelectorAll<HTMLElement>('[data-sd-knob]').forEach((k) => {
      const i = +k.dataset.sdKnob!;
      let n = 0, kl: number | null = null, ka = 0, moved = false, rot = 0;
      const rotor = () => k.querySelector('.wr-hp-rotor')?.setAttribute('transform', `rotate(${(rot % 360).toFixed(1)})`);
      const step = (d: number) => { if (!this.edit) deck.post({ turn: { knob: i, by: d } }); };
      k.addEventListener('wheel', (e) => {
        e.preventDefault();
        n += e.deltaMode ? e.deltaY * 40 : e.deltaY;
        while (Math.abs(n) >= 100) { const d = -Math.sign(n); n += d * 100; rot += d * 15; step(d); }
        rotor();
      }, { passive: false });
      const ang = (e: PointerEvent) => { const r = k.getBoundingClientRect(); return (Math.atan2(e.clientY - (r.top + r.height / 2), e.clientX - (r.left + r.width / 2)) * 180) / Math.PI; };
      k.addEventListener('pointerdown', (e) => { e.stopPropagation(); kl = ang(e); ka = 0; moved = false; k.setPointerCapture(e.pointerId); });
      k.addEventListener('pointermove', (e) => {
        if (kl === null) return;
        const a = ang(e);
        let d = a - kl;
        if (d > 180) d -= 360; else if (d < -180) d += 360;
        kl = a; ka += d; rot += d;
        while (Math.abs(ka) >= 15) { const s = Math.sign(ka); ka -= s * 15; moved = true; step(s); }
        rotor();
      });
      k.addEventListener('pointerup', (e) => { e.stopPropagation(); kl = null; if (moved) e.preventDefault(); k.dataset.moved = moved ? '1' : ''; });
    });
  }

  /** A key pressed: POST press down. Why: MOMENTARY keys are on while held. */
  private down(e: PointerEvent): void {
    const b = (e.target as HTMLElement).closest<HTMLElement>('[data-sd-key]');
    if (!b || this.edit || !deck.online) return;
    const i = +b.dataset.sdKey!;
    if (!this.page.keys[i]) return;
    this.held.add(i);
    b.setPointerCapture(e.pointerId);
    deck.post({ press: { key: i, down: true } });
    this.paintValues();
  }

  /** A key released: POST press up. Why: MOMENTARY keys go off when released. */
  private up(e: PointerEvent): void {
    const b = (e.target as HTMLElement).closest<HTMLElement>('[data-sd-key]');
    if (!b) return;
    const i = +b.dataset.sdKey!;
    if (!this.held.delete(i)) return;
    deck.post({ press: { key: i, down: false } });
    this.paintValues();
  }

  /** Handles a click: EDIT, PUSH, NEW, DEL, a page, or a key or knob (bind with EDIT, else push the knob home). Why: one listener for the rack. */
  private click(e: Event): void {
    const t = e.target as HTMLElement;
    if (!deck.online) return;
    const sd = t.closest<HTMLElement>('[data-sd]')?.dataset.sd;
    if (sd === 'edit') { this.edit = !this.edit; this.render(); return; }
    if (sd === 'push') { deck.post({ push: true }); return; }
    if (sd === 'new') {
      const pages = [...deck.d.pages];
      pages.splice(deck.d.page + 1, 0, blank(`PAGE ${pages.length + 1}`));
      deck.savePages(pages);
      deck.post({ page: deck.d.page + 1 });
      return;
    }
    if (sd === 'del') {
      const b = t.closest<HTMLElement>('[data-sd]')!;
      if (dotMenuOpenFrom(b)) { closeDotMenu(); return; }
      openDotMenu(b, [{ value: '', label: 'KEEP IT' }, { value: 'yes', label: `DELETE ${this.page.name}` }], '', (v) => {
        if (v !== 'yes' || deck.d.pages.length < 2) return;
        const pages = deck.d.pages.filter((_, n) => n !== deck.d.page);
        deck.savePages(pages);
      }, undefined, 'delete the page');
      return;
    }
    const pg = t.closest<HTMLElement>('[data-sd-page]');
    if (pg) {
      const n = +pg.dataset.sdPage!;
      if (this.edit && n === deck.d.page) {
        openDotKeyboard({ title: 'PAGE NAME', value: this.page.name, max: 16, done: (v) => this.change((p) => { p.name = v || p.name; }) });
        return;
      }
      deck.d.page = n; deck.post({ page: n }); this.render();
      return;
    }
    const key = t.closest<HTMLElement>('[data-sd-key]');
    if (key && this.edit) { void this.bindKey(key, +key.dataset.sdKey!); return; }
    const knob = t.closest<HTMLElement>('[data-sd-knob]');
    if (knob) {
      const i = +knob.dataset.sdKnob!;
      if (this.edit) { void this.bindKnob(knob, i); return; }
      if (!knob.dataset.moved) deck.post({ turn: { knob: i, push: true } });
    }
  }

  /** Changes the page shown with `f` and saves all pages. Why: each edit of the page. */
  private change(f: (p: DeckPage) => void): void {
    const pages: DeckPage[] = JSON.parse(JSON.stringify(deck.d.pages));
    const p = pages[deck.d.page];
    if (!p) return;
    f(p);
    deck.savePages(pages);
  }

  /** EDIT: opens the menus to pick a module, then one of its parameters of the given kinds. Why: bindKey and bindKnob use it. */
  private async pick(anchor: HTMLElement, kinds: string[], title: string, done: (p: ParamInfo | null) => void): Promise<void> {
    if (dotMenuOpenFrom(anchor)) { closeDotMenu(); return; }
    const all = (await deck.loadParams()).filter((p) => kinds.includes(p.kind));
    const mods = [...new Set(all.map((p) => p.module))].sort();
    openDotMenu(anchor, [{ value: '', label: 'CLEAR' }, ...mods.map((m) => ({ value: m, label: m.toUpperCase(), title: `${all.filter((p) => p.module === m).length} controls` }))], '', (m) => {
      if (!m) { done(null); return; }
      const list: DotChoice[] = all.filter((p) => p.module === m).map((p) => ({ value: p.path, label: p.label, title: `${p.path} (${p.kind})` }));
      requestAnimationFrame(() => openDotMenu(anchor, list, '', (path) => done(all.find((p) => p.path === path) ?? null), undefined, `${title}: ${m}`));
    }, undefined, title);
  }

  /** EDIT: binds key `i`: a parameter, then how it acts (or the value it sets), then its label. Why: the editor of a key. */
  private async bindKey(anchor: HTMLElement, i: number): Promise<void> {
    await this.pick(anchor, ['bool', 'action', 'enum'], `KEY ${i + 1}`, (p) => {
      if (!p) { this.change((pg) => { pg.keys[i] = null; }); return; }
      const label = (p.label.split(' · ').pop() ?? p.label).slice(0, 12);
      const finish = (mode: DeckKey['mode'], value?: unknown) =>
        openDotKeyboard({ title: `KEY ${i + 1} LABEL`, value: label, max: 12, done: (v) => this.change((pg) => { pg.keys[i] = { label: v || label, path: p.path, mode, ...(value !== undefined ? { value } : {}) }; }) });
      requestAnimationFrame(() => {
        if (p.kind === 'action') { finish('action'); return; }
        if (p.kind === 'enum') {
          openDotMenu(anchor, (p.options ?? []).map((o) => ({ value: o, label: o.toUpperCase() })), '', (o) => finish('set', o), undefined, 'the value it sets');
          return;
        }
        openDotMenu(anchor, [{ value: 'latch', label: 'LATCH', title: 'each press flips it' }, { value: 'momentary', label: 'MOMENTARY', title: 'on while held' }], 'latch',
          (m) => finish(m as DeckKey['mode']), undefined, 'how it acts');
      });
    });
  }

  /** EDIT: binds knob `i` to a number parameter, then its label. Why: the editor of a knob. */
  private async bindKnob(anchor: HTMLElement, i: number): Promise<void> {
    await this.pick(anchor, ['number'], `KNOB ${i + 1}`, (p) => {
      if (!p) { this.change((pg) => { pg.knobs[i] = null; }); return; }
      const label = (p.label.split(' · ').slice(-2).join(' ')).slice(0, 12);
      requestAnimationFrame(() => openDotKeyboard({ title: `KNOB ${i + 1} LABEL`, value: label, max: 12, done: (v) => this.change((pg) => { pg.knobs[i] = { label: v || label, path: p.path, scale: 1 }; }) }));
    });
  }

  /** Gives the API call of the control under the pointer. Why: the API hover shows how to drive each control. */
  private apiOf(el: Element): ApiTarget | null {
    if (!this.el.contains(el)) return null;
    const h = el as HTMLElement;
    const module = 'STREAM DECK', does = 'Pages of 36 keys and 6 knobs bound to any control, on screen and on the device';
    const key = h.closest<HTMLElement>('[data-sd-key]');
    if (key) {
      const i = +key.dataset.sdKey!, k = this.page.keys[i];
      return { module, does, control: `KEY ${i + 1}${k ? ` · ${k.label}` : ''}`, value: k ? k.path : 'empty', range: 'down true / false', method: 'POST', path: '/api/streamdeck', body: { press: { key: i, down: true } }, read: `/api/streamdeck/values → .keys[${i}].lit` };
    }
    const knob = h.closest<HTMLElement>('[data-sd-knob]');
    if (knob) {
      const i = +knob.dataset.sdKnob!, k = this.page.knobs[i];
      return { module, does, control: `KNOB ${i + 1}${k ? ` · ${k.label}` : ''}`, value: k ? k.path : 'empty', range: 'by: detents (±)', method: 'POST', path: '/api/streamdeck', body: { turn: { knob: i, by: 1 } }, read: `/api/streamdeck/values → .knobs[${i}].value` };
    }
    if (h.closest('.sd-wheel')) return { module, does, control: 'PAGE', value: String(deck.d.page + 1), range: `1 … ${deck.d.pages.length}`, method: 'POST', path: '/api/streamdeck', body: { page: deck.d.page }, read: '/api/streamdeck → .page' };
    if (h.closest('[data-sd="push"]')) return { module, does, control: 'PUSH TO STREAM DECK', value: deck.d.device.found ? deck.d.device.kind : 'no device', range: 'true', method: 'POST', path: '/api/streamdeck', body: { push: true }, read: '/api/streamdeck → .device' };
    return null;
  }
}

