import './style.scss'

import init, { Board } from '../wasm/pkg/wasm.js';

await init();

const board = new Board(2, 2);

function logValues(board: Board) {
  const width = board.width();
  const height = board.height();

  console.log(
    Array.from({ length: height }, (_, y) =>
      Array.from({ length: width }, (_, x) => board.get(x, y)).join(",")
    ).join("\n")
  );
}
logValues(board);
board.set(0,0,1);
board.set(1,0,1);
board.set(0,1,1);
board.set(1,1,1);
logValues(board);
board.swap();
logValues(board);
board.swap();
logValues(board);


