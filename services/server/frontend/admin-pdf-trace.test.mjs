import assert from 'node:assert/strict';
import test from 'node:test';
import { readFileSync } from 'node:fs';
import { runInNewContext } from 'node:vm';
import { deflateSync } from 'node:zlib';

const admin = readFileSync(new URL('../static/admin.js', import.meta.url), 'utf8');
const traceCode = admin.slice(admin.indexOf('// PDF trace:'), admin.indexOf('function renderPdfTrace('));
const api = runInNewContext(`${traceCode}\n({ findPdfTraceToken, normalizePdfTraceToken })`, { Blob, Response, DecompressionStream, Uint8Array, String });
const token = '3FA9C1D2E4B5A6978877665544332211AABBCCDDEEFF00112233445566778899';
const encoder = new TextEncoder();
const join = (...parts) => { const chunks = parts.map((part) => (typeof part === 'string' ? encoder.encode(part) : part)); const out = new Uint8Array(chunks.reduce((n, c) => n + c.length, 0)); let at = 0; chunks.forEach((c) => { out.set(c, at); at += c.length; }); return out; };

test('reads the trace id from an uncompressed PDF information dictionary (pdfLaTeX, LuaLaTeX)', async () => {
  const pdf = join('%PDF-1.5\n1 0 obj\n<< /Producer (pdfTeX) /LatexCoreTrace (', token, ') >>\nendobj\n%%EOF\n');
  assert.equal(await api.findPdfTraceToken(pdf), token);
});

test('reads the trace id from a compressed object stream (XeLaTeX)', async () => {
  const objectStream = deflateSync(Buffer.from(`<</Producer(xdvipdfmx)/LatexCoreTrace(${token.toLowerCase()})>>`));
  const pdf = join('%PDF-1.5\n5 0 obj\n<< /Type /ObjStm /Filter /FlateDecode >>\nstream\n', deflateSync(Buffer.from('BT /F1 9 Tf (junk) Tj ET')), '\nendstream\nendobj\n6 0 obj\n<< /Filter /FlateDecode >>\nstream\r\n', objectStream, '\r\nendstream\nendobj\n%%EOF\n');
  assert.equal(await api.findPdfTraceToken(pdf), token);
});

test('returns null for PDFs without a trace and survives corrupt streams', async () => {
  const pdf = join('%PDF-1.4\n1 0 obj\n<< /Filter /FlateDecode >>\nstream\nnot-deflate\nendstream\nendobj\n%%EOF\n');
  assert.equal(await api.findPdfTraceToken(pdf), null);
});

test('normalizes pasted trace ids', () => {
  assert.equal(api.normalizePdfTraceToken(` LatexCoreTrace-${token.toLowerCase()} `), token);
  assert.equal(api.normalizePdfTraceToken(`LatexCoreTrace (${token})`), token);
  assert.equal(api.normalizePdfTraceToken('LatexCoreTrace-XYZ'), null);
});
