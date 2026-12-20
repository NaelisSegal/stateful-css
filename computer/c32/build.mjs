// Share the clock, click tape, bank controller and page generator with C12.
process.env.C32 = '1';
await import('../c12-clock/build.mjs');
