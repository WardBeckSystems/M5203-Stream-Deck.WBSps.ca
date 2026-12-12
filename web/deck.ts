/*! Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). */
/**
 * STREAM DECK, kept by the Ward-Beck Audio Tap (this repo's rust/, /api/streamdeck): the pages, the page shown, the
 * device. The page's values (/api/streamdeck/values) are polled four times a second while the rack shows.
 */

import { ShownTimer } from '../../src/modules/visible-loop';

const DAEMON = 'http://localhost:8467';

export interface DeckKey { label: string; path: string; mode: 'latch' | 'momentary' | 'action' | 'set'; value?: unknown }
export interface DeckKnob { label: string; path: string; scale: number; home?: number }
export interface DeckPage { name: string; keys: (DeckKey | null)[]; knobs: (DeckKnob | null)[] }
export interface DeckDevice { found: boolean; pushed: boolean; kind: string; serial: string; error: string }
export interface Deck { page: number; pages: DeckPage[]; device: DeckDevice; cols: number; rows: number; knobs: number; device_driver: boolean }
export interface DeckValues { page: number; keys: { value: unknown; lit: boolean }[]; knobs: { value: unknown }[] }
export interface ParamInfo { path: string; label: string; module: string; kind: string; min?: number; max?: number; unit?: string; step?: number; options?: string[] }

export const COLS = 9, ROWS = 4, KNOBS = 6;
const blank = (name: string): DeckPage => ({ name, keys: Array(COLS * ROWS).fill(null), knobs: Array(KNOBS).fill(null) });
export const fresh = (): Deck => ({ page: 0, pages: [blank('PAGE 1')], device: { found: false, pushed: false, kind: '', serial: '', error: '' }, cols: COLS, rows: ROWS, knobs: KNOBS, device_driver: false });
export { blank };

class DeckState {
  d: Deck = fresh();
  v: DeckValues | null = null;
  online = false;
  params: ParamInfo[] | null = null;
  private listeners = new Set<() => void>();
  private valueCbs = new Set<() => void>();
  private shape = '';
  private vshape = '';
  private timer = new ShownTimer(250, () => void this.poll());
  private ticks = 0;
  private busy = false;

  onChange(cb: () => void): void { this.listeners.add(cb); }
  onValues(cb: () => void): void { this.valueCbs.add(cb); }
  private emit(): void { this.listeners.forEach((cb) => cb()); }
  watch(el: Element): void { this.timer.watch(el); }

  async poll(): Promise<void> {
    if (this.busy) return;
    this.busy = true;
    try {
      // the pages and the device each second, the values every tick
      if (!this.online || this.ticks++ % 4 === 0) await this.read();
      const v: DeckValues = await (await fetch(`${DAEMON}/api/streamdeck/values`, { cache: 'no-store' })).json();
      const s = JSON.stringify(v);
      if (s !== this.vshape) { this.vshape = s; this.v = v; this.valueCbs.forEach((cb) => cb()); }
    } catch {
      if (this.online) { this.online = false; this.d = fresh(); this.v = null; this.shape = ''; this.emit(); }
    } finally { this.busy = false; }
  }

  private async read(): Promise<void> {
    this.take(await (await fetch(`${DAEMON}/api/streamdeck`, { cache: 'no-store' })).json());
  }

  private take(d: Deck): void {
    if (!d || !Array.isArray(d.pages)) return;
    this.d = d;
    this.online = true;
    const s = JSON.stringify(d);
    if (s !== this.shape) { this.shape = s; this.emit(); }
  }

  post(body: Record<string, unknown>): void {
    if (!this.online) return;
    void fetch(`${DAEMON}/api/streamdeck`, { method: 'POST', headers: { 'Content-Type': 'application/json' }, body: JSON.stringify(body) })
      .then(async (r) => { if (r.ok) this.take(await r.json()); })
      .catch(() => {})
      .finally(() => { this.vshape = ''; });
  }

  /** the editor's pages, all of them (shown at once) */
  savePages(pages: DeckPage[]): void {
    this.d = { ...this.d, pages };
    this.shape = '';
    this.emit();
    this.post({ pages });
  }

  /** every parameter the Tap has (the editor's lists), read once */
  async loadParams(): Promise<ParamInfo[]> {
    if (this.params) return this.params;
    const r = await (await fetch(`${DAEMON}/api/params`, { cache: 'no-store' })).json();
    this.params = (r.params ?? []) as ParamInfo[];
    return this.params;
  }
}

export const deck = new DeckState();
