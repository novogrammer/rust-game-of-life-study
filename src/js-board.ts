import type { Board } from './board';

function nextState(currentState: number, neighborCount: number): number {
  switch (neighborCount) {
    case 3:
      return 1;
    case 2:
      return currentState;
    default:
      return 0;
  }
}

export class JsBoard implements Board {
  private readonly boardWidth: number;
  private readonly boardHeight: number;
  private ping: Uint8Array;
  private pong: Uint8Array;

  constructor(width: number, height: number) {
    if (
      !Number.isInteger(width) || !Number.isInteger(height) ||
      width <= 0 || height <= 0 ||
      width > 0x7fffffff || height > 0x7fffffff
    ) {
      throw new RangeError('grid dimensions must be integers between 1 and i32::MAX');
    }

    this.boardWidth = width;
    this.boardHeight = height;
    this.ping = new Uint8Array(width * height);
    this.pong = new Uint8Array(width * height);
  }

  width(): number {
    return this.boardWidth;
  }

  height(): number {
    return this.boardHeight;
  }

  get(indexX: number, indexY: number): number {
    return this.ping[this.calcIndex(indexX, indexY)];
  }

  set(indexX: number, indexY: number, value: number): void {
    this.ping[this.calcIndex(indexX, indexY)] = value;
  }

  dump(): Uint8Array {
    return this.ping.slice();
  }

  update(): void {
    for (let indexY = 0; indexY < this.boardHeight; indexY++) {
      for (let indexX = 0; indexX < this.boardWidth; indexX++) {
        const neighborCount = this.countNeighbors(indexX, indexY);
        const currentState = this.get(indexX, indexY);
        this.pong[this.calcIndex(indexX, indexY)] = nextState(currentState, neighborCount);
      }
    }
    this.swap();
  }

  private calcIndex(indexX: number, indexY: number): number {
    const remainderX = indexX % this.boardWidth;
    const remainderY = indexY % this.boardHeight;
    const x = remainderX < 0 ? remainderX + this.boardWidth : remainderX;
    const y = remainderY < 0 ? remainderY + this.boardHeight : remainderY;
    return y * this.boardWidth + x;
  }

  private countNeighbors(indexX: number, indexY: number): number {
    let count = 0;
    for (let dy = -1; dy <= 1; dy++) {
      for (let dx = -1; dx <= 1; dx++) {
        if (dy === 0 && dx === 0) {
          continue;
        }
        count += this.get(indexX + dx, indexY + dy);
      }
    }
    return count;
  }

  private swap(): void {
    const previous = this.ping;
    this.ping = this.pong;
    this.pong = previous;
  }
}
