import './style.scss'

import init, { Board } from '../wasm/pkg/wasm.js';

await init();

const board = new Board(2, 2);

function logValues(){
  console.log(
    [[0, 0], [1, 0], [0, 1], [1, 1]]
      .map(([x, y]) => board.get(x, y))
      .join(",")
  );
}
logValues();
board.set(0,0,1);
board.set(1,0,1);
board.set(0,1,1);
board.set(1,1,1);
logValues();
board.swap();
logValues();
board.swap();
logValues();


