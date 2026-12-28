import './style.scss'

import init, { Board } from '../wasm/pkg/wasm.js';

await init();

const board = new Board(100, 100);

console.log(board.width());
