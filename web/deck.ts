/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * The face's state of STREAM DECK: the pages, the page shown and the device, as the Tap keeps them (this repository's
 * rust/, /api/streamdeck).
 *
 * Why a separate file: index.ts draws the rack and handles the clicks; this file holds the state, the poll and the
 * POSTs. The poll reads the page's values (/api/streamdeck/values) four times each second, only while the rack shows.
 *
 * Used by: index.ts.
 */

import { ShownTimer } from '../../src/modules/visible-loop';
import { tapBase } from '../../src/core/tap-base';

/** The Tap's address. Why: the face polls the Tap's API (Application Programming Interface). */
const DAEMON = tapBase();

/** A key bound to a parameter, as the Tap keeps it. Why: the type of a page's key. */
export interface DeckKey { label: string; path: string; mode: 'latch' | 'momentary' | 'tap_or_hold' | 'action' | 'set'; value?: unknown }
/** A knob bound to a number parameter. Why: the type of a page's knob. */
export interface DeckKnob { label: string; path: string; scale: number; home?: number }
/** One page: a name, 36 keys and 6 knobs (null = empty). Why: the type of a page. */
export interface DeckPage { name: string; keys: (DeckKey | null)[]; knobs: (DeckKnob | null)[] }
/** The USB (Universal Serial Bus) device's state. Why: the PUSH lamp shows it. */
export interface DeckDevice { found: boolean; pushed: boolean; kind: string; serial: string; error: string }
/** The reply of GET /api/streamdeck. Why: the type of the reply. */
export interface Deck { page: number; pages: DeckPage[]; device: DeckDevice; cols: number; rows: number; knobs: number; device_driver: boolean }
/** The reply of GET /api/streamdeck/values. Why: the type of the reply. */
export interface DeckValues { page: number; keys: { value: unknown; lit: boolean }[]; knobs: { value: unknown }[] }
/** One parameter of GET /api/params. Why: the editor's lists of modules and controls. */
export interface ParameterInformation { path: string; label: string; module: string; kind: string; min?: number; max?: number; unit?: string; step?: number; options?: string[] }

/** The deck's shape: 9 × 4 keys, 6 knobs. Why: the same numbers as the Tap's `COLUMNS`, `ROWS`, `KNOBS`. */
export const COLUMNS = 9, ROWS = 4, KNOBS = 6;
/** Makes an empty page. Why: NEW and the state without a Tap. */
const blank = (name: string): DeckPage => ({ name, keys: Array(COLUMNS * ROWS).fill(null), knobs: Array(KNOBS).fill(null) });
/** Makes the state without a Tap: one blank page. Why: the face draws an idle rack. */
export const fresh = (): Deck => ({ page: 0, pages: [blank('PAGE 1')], device: { found: false, pushed: false, kind: '', serial: '', error: '' }, cols: COLUMNS, rows: ROWS, knobs: KNOBS, device_driver: false });
export { blank };

/**
 * The deck's state on the face: the last reply, the values, the listeners and the poll.
 *
 * Why: one state for the whole rack; the view redraws when the pages change and paints when the values change.
 */
class DeckState {
  reply: Deck = fresh();
  values: DeckValues | null = null;
  online = false;
  parameters: ParameterInformation[] | null = null;
  private listeners = new Set<() => void>();
  private valueListeners = new Set<() => void>();
  private shape = '';
  private valuesShape = '';
  private timer = new ShownTimer(250, () => void this.poll());
  private ticks = 0;
  private busy = false;

  /** Adds a listener for a change of the pages or the device. Why: the view redraws. */
  onChange(listener: () => void): void { this.listeners.add(listener); }
  /** Adds a listener for new values. Why: the view paints the lit keys and the knob values. */
  onValues(listener: () => void): void { this.valueListeners.add(listener); }
  /** Calls each change listener. Why: one call after each change. */
  private emit(): void { this.listeners.forEach((listener) => listener()); }
  /** Polls only while `el` shows. Why: "lazy off screen". */
  watch(element: Element): void { this.timer.watch(element); }

  /** Reads the pages (each second) and the values (each tick). Why: ShownTimer calls it four times each second. */
  async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      // The pages and the device each second, the values at each tick.
      if (!this.online || this.ticks++ % 4 === 0) await this.read();
      const values: DeckValues = await (await fetch(`${DAEMON}/api/streamdeck/values`, { cache: 'no-store' })).json();
      const text = JSON.stringify(values);
      if (text !== this.valuesShape) { this.valuesShape = text; this.values = values; this.valueListeners.forEach((listener) => listener()); }
    } catch {
      if (this.online) { this.online = false; this.reply = fresh(); this.values = null; this.shape = ''; this.emit(); }
    } finally { this.busy = false; }
  }

  /** Reads GET /api/streamdeck. Why: the pages and the device. */
  private async read(): Promise<void> {
    this.take(await (await fetch(`${DAEMON}/api/streamdeck`, { cache: 'no-store' })).json());
  }

  /** Keeps a reply and tells the listeners when it changed. Why: GET and POST give the same reply. */
  private take(reply: Deck): void {
    if (!reply || !Array.isArray(reply.pages)) return;
    this.reply = reply;
    this.online = true;
    const text = JSON.stringify(reply);
    if (text !== this.shape) { this.shape = text; this.emit(); }
  }

  /** Sends a POST /api/streamdeck and keeps its reply. Why: each press, turn, page and edit. */
  post(body: Record<string, unknown>): void {
    if (!this.online) return;
    void fetch(`${DAEMON}/api/streamdeck`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
      .then(async (response) => { if (response.ok) this.take(await response.json()); })
      .catch(() => {})
      .finally(() => { this.valuesShape = ''; });
  }

  /** Keeps and sends all the pages of the editor. Why: the face shows the change at once, before the reply. */
  savePages(pages: DeckPage[]): void {
    this.reply = { ...this.reply, pages };
    this.shape = '';
    this.emit();
    this.post({ pages });
  }

  /** Reads each parameter of the Tap (one time). Why: the editor's lists. */
  async loadParameters(): Promise<ParameterInformation[]> {
    if (this.parameters) return this.parameters;
    const reply = await (await fetch(`${DAEMON}/api/params`, { cache: 'no-store' })).json();
    this.parameters = (reply.params ?? []) as ParameterInformation[];
    return this.parameters;
  }
}

/** The one deck state. Why: index.ts reads and changes it. */
export const deck = new DeckState();
