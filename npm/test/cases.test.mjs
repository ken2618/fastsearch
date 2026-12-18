import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { Engine, analyze, initSync, interfaceVersion, normalize } from '../dist/fastsearch.js';

initSync({ module: await readFile(new URL('../dist/fastsearch_bg.wasm', import.meta.url)) });

const load = async (name) => {
	const cases = JSON.parse(await readFile(new URL(`../../tests/cases/${name}`, import.meta.url), 'utf8'));
	assert.equal(cases.format, 1);
	return cases;
};

const utf16 = (text, index) => [...text].slice(0, index).join('').length;

const config = (value) => ({
	fields: value.fields,
	...(value.typo_tolerance ? { typoTolerance: value.typo_tolerance } : {})
});

const stored = (value) => value.map((blob) => ({ name: blob.name, bytes: Uint8Array.from(blob.bytes) }));

const outcome = (run) => {
	try {
		run();
		return { ok: true };
	} catch (error) {
		assert.equal(error.name, 'FastSearchError', String(error));
		assert.equal(typeof error.detail, 'string');
		return { error: error.code };
	}
};

const options = (value) =>
	value === undefined
		? undefined
		: Object.fromEntries(
				Object.entries(value).map(([key, entry]) => [key.replace(/_(\w)/g, (_, letter) => letter.toUpperCase()), entry])
			);

const call = (engine, step) => {
	switch (step.method) {
		case 'put':
			return outcome(() => engine.put(step.document));
		case 'delete':
			return outcome(() => engine.delete(step.id));
		case 'batch':
			return outcome(() => engine.batch(step.operations));
		case 'clear':
			return outcome(() => engine.clear());
		case 'commit':
			return outcome(() => engine.commit());
		case 'search':
			return outcome(() => engine.search(step.query, options(step.options)));
		case 'highlight':
			return outcome(() => engine.highlight(step.query, step.fields, options(step.options)));
		case 'versions':
			return outcome(() => engine.versions());
		default:
			throw new Error(`unknown method ${step.method}`);
	}
};

test('interface version', () => {
	assert.equal(interfaceVersion(), 1);
});

test('normalize', () => {
	assert.equal(normalize('Crème Brûlée'), 'creme brulee');
});

test('analyze cases', async () => {
	for (const { name, text, tokens } of (await load('analyze.json')).analyze) {
		const expected = tokens.map((token) => ({ ...token, start: utf16(text, token.start), end: utf16(text, token.end) }));
		assert.deepEqual(analyze(text), expected, name);
	}
});

test('engine cases', async () => {
	for (const testCase of (await load('engine.json')).engine) {
		let engine;
		const opened = outcome(() => {
			engine = Engine.open(config(testCase.config), stored(testCase.stored));
		});
		if (!engine) {
			assert.deepEqual(opened, testCase.open, testCase.name);
			continue;
		}
		assert.deepEqual({ status: engine.status }, testCase.open, testCase.name);
		testCase.calls.forEach((step, index) => assert.deepEqual(call(engine, step), step.expect, `${testCase.name} call ${index}`));
		engine.free();
	}
});

test('malformed input is a TypeError', () => {
	assert.throws(() => Engine.open({ fields: 'title' }, []), TypeError);
});
