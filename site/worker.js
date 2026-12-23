// Runs the WebAssembly engine off the main thread.
import init, { catalog, generate, replay, tex, versions } from './engine/integral_lab.js';

const ready = init();

self.onmessage = async (event) => {
  const { id, op, args } = event.data;
  try {
    await ready;
    let text;
    if (op === 'catalog') text = catalog();
    else if (op === 'versions') text = versions();
    else if (op === 'generate') text = generate(args.level, args.family, args.seed, JSON.stringify(args.history));
    else if (op === 'replay') text = replay(JSON.stringify(args.recipe));
    else if (op === 'tex') text = tex(JSON.stringify(args.recipe), args.answers);
    else throw new Error(`unknown operation ${op}`);
    const reply = JSON.parse(text);
    self.postMessage({ id, ok: reply.ok, value: reply.value, error: reply.error });
  } catch (error) {
    self.postMessage({ id, ok: false, error: String(error?.message ?? error) });
  }
};
