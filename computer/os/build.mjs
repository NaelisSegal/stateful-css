#!/usr/bin/env node
// Writes the page with the operating system, from boot.hex. Usage: node computer/os/build.mjs
process.env.C12_OS = '1';
await import('../c12-clock/build.mjs');
