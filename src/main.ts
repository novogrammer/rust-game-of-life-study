import './style.scss'

import init, { Board } from '../wasm/pkg/wasm.js';

await init();

const board = new Board(2, 2);

console.log([board.get(0,0),board.get(1,0),board.get(0,1),board.get(1,1)].join(","));

// board.set(0,0,1);
// board.set(1,0,1);
// board.set(0,1,1);
// board.set(1,1,1);


console.log(board.width());
