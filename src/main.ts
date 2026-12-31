import './style.scss'

import init, { Board as WasmBoard } from '../wasm/pkg/wasm.js';
import type { Board } from './board';
import { benchmark, benchmarkWasmBatch } from './benchmark';
import { JsBoard } from './js-board';

await init();

const board = new WasmBoard(8, 8);

function logValues(board: Board) {
  const width = board.width();
  const height = board.height();

  console.log(
    Array.from({ length: height }, (_, y) =>
      Array.from({ length: width }, (_, x) => board.get(x, y)).join(",")
    ).join("\n")
  );
}
function setupGlider(board: Board){
  board.set(1,0,1);
  board.set(2,1,1);
  board.set(0,2,1);
  board.set(1,2,1);
  board.set(2,2,1);
}

logValues(board);
setupGlider(board);
logValues(board);
board.update();
logValues(board);
board.update();
logValues(board);

function runBenchmarks() {
  const width = 128;
  const height = 128;
  const iterations = 100_000;
  const wasmBoard = new WasmBoard(width, height);
  try {
    const wasmBatchBoard = new WasmBoard(width, height);
    try {
      const jsBoard = new JsBoard(width, height);
      setupGlider(wasmBoard);
      setupGlider(wasmBatchBoard);
      setupGlider(jsBoard);

      const wasmResult = benchmark(wasmBoard, iterations);
      const wasmBatchResult = benchmarkWasmBatch(wasmBatchBoard, iterations);
      const jsResult = benchmark(jsBoard, iterations);

      const wasmValues = wasmBoard.dump();
      for (const values of [wasmBatchBoard.dump(), jsBoard.dump()]) {
        if (
          wasmValues.length !== values.length ||
          !wasmValues.every((value, index) => value === values[index])
        ) {
          throw new Error('Benchmark boards do not match');
        }
      }

      console.table([
        { implementation: 'Rust/Wasm (JS loop)', ...wasmResult },
        { implementation: 'Rust/Wasm (Rust loop)', ...wasmBatchResult },
        { implementation: 'JavaScript (JS loop)', ...jsResult },
      ]);
    } finally {
      wasmBatchBoard.free();
    }
  } finally {
    wasmBoard.free();
  }
}

const benchmarkButton = document.querySelector<HTMLButtonElement>('#benchmark-button');
const benchmarkStatus = document.querySelector<HTMLParagraphElement>('#benchmark-status');
if (!benchmarkButton || !benchmarkStatus) {
  throw new Error('Benchmark controls were not found');
}

benchmarkButton.disabled = false;
benchmarkStatus.textContent = 'ボタンを押すと3方式を計測し、結果をコンソールに表示します。';

benchmarkButton.addEventListener('click', async () => {
  if (benchmarkButton.disabled) {
    return;
  }

  benchmarkButton.disabled = true;
  benchmarkButton.textContent = '計測中…';
  benchmarkStatus.textContent = '計測中です。完了までお待ちください。';

  try {
    // 計測がメインスレッドを使う前に、ボタンと状態表示を描画する。
    await new Promise<void>((resolve) => {
      requestAnimationFrame(() => requestAnimationFrame(() => resolve()));
    });
    runBenchmarks();
    benchmarkStatus.textContent = '計測が完了しました。結果はコンソールで確認できます。';
  } catch (error) {
    console.error(error);
    benchmarkStatus.textContent = '計測に失敗しました。コンソールを確認して、再実行してください。';
  } finally {
    benchmarkButton.disabled = false;
    benchmarkButton.textContent = '計測する';
  }
});
