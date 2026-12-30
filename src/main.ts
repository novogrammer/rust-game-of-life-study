import './style.scss'

import init, { Board } from '../wasm/pkg/wasm.js';

await init();

const board = new Board(8, 8);

function logValues(board: Board) {
  const width = board.width();
  const height = board.height();

  console.log(
    Array.from({ length: height }, (_, y) =>
      Array.from({ length: width }, (_, x) => board.get(x, y)).join(",")
    ).join("\n")
  );
}
function setupGlider(board:Board){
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


