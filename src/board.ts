export interface Board {
  width(): number;
  height(): number;
  get(x: number, y: number): number;
  set(x: number, y: number, value: number): void;
  update(): void;
  dump(): Uint8Array;
}
