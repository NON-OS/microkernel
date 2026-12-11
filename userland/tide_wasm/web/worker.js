// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.
// A Tide worker: the module instance on the shared memory, its stack and
// thread-local block set, parked in tide_worker to take matmul chunks.
onmessage = async ({ data: { module, memory, stack, tls } }) => {
  const w = (await WebAssembly.instantiate(module, { env: { memory } })).exports;
  w.__stack_pointer.value = stack;
  w.__wasm_init_tls(tls);
  postMessage("ready");
  w.tide_worker();
};
