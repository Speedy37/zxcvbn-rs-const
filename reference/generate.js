// Writes tests/fixtures from the original JavaScript implementation.
// zxcvbn.js is dist/zxcvbn.js of https://github.com/dropbox/zxcvbn, unmodified.
'use strict';
const fs = require('fs');
const path = require('path');
const root = path.join(__dirname, '..');

const REFERENCE_YEAR = 2026;
const PASSWORD_COUNT = 1500;

function replace(text, from, to) {
  if (text.split(from).length !== 2) throw new Error(`unexpected zxcvbn.js: ${from}`);
  return text.replace(from, () => to);
}

// The bundle ends by returning its main module, number 4. Return its `require` instead,
// to reach the other modules.
const source = fs.readFileSync(path.join(__dirname, 'zxcvbn.js'), 'utf8');
let patched = replace(source, '},{},[4])(4)', '},{},[4])');
// Deliberate difference: the original stops at 2019.
patched = replace(patched, String.raw`/19\d\d|200\d|201\d/g`, String.raw`/19\d\d|20\d\d/g`);
const bundle = { exports: {} };
new Function('module', 'exports', patched)(bundle, bundle.exports);
const [graphs, , lists, zxcvbn, matching, scoring] = [1, 2, 3, 4, 5, 6].map((i) => bundle.exports(i));
scoring.REFERENCE_YEAR = REFERENCE_YEAR;

for (const [name, words] of Object.entries(lists)) {
  const file = name === 'english_wikipedia' ? 'english_wiki' : name;
  const data = fs.readFileSync(path.join(root, 'data', `${file}.txt`), 'utf8');
  if (data !== words.join('\n') + '\n') throw new Error(`data/${file}.txt differs`);
}

// mulberry32, for the same passwords every time
let seed = 1;
function random(n) {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) % n;
}
const pick = (array) => array[random(array.length)];

const FRAGMENTS = [
  'qwerty', 'zxcvbn', 'aoeu', 'QWE', 'TyU', 'mnbv', ')(*', '7894', '159', '/*-',
  '1991', '2024', '2031', '1899', '11/20/91', '1-1-1999', '111504', '3 4 2001', '13.13.13',
  'aaa', 'abcabc', 'aabaab', '0123', 'zyx', 'aceg', 'ZYX', '4bc', '{0', '$5', '|1', '%', ' ', 'é', '日本',
];
const VARIATIONS = [
  (word) => word,
  (word) => word,
  (word) => word[0].toUpperCase() + word.slice(1),
  (word) => word.toUpperCase(),
  (word) => word.slice(0, -1) + word.slice(-1).toUpperCase(),
  (word) => [...word].reverse().join(''),
  (word) => word.replace(/a/g, '4').replace(/e/g, '3').replace(/o/g, '0'),
  (word) => word.replace(/a/g, '@').replace(/i/g, '1').replace(/s/g, '$').replace(/l/g, '1'),
];
const PARTS = [
  () => pick(VARIATIONS)(pick(pick(Object.values(lists)))),
  () => pick(VARIATIONS)(pick(pick(Object.values(lists)))),
  () => pick(FRAGMENTS),
  () => String.fromCharCode(33 + random(94)),
];
const passwords = new Set(['', 'a', 'password', 'Password', 'PASSWORD', 'p4$$w0rd', 'drowssap', 'aaaaaaaa']);
while (passwords.size < PASSWORD_COUNT) {
  passwords.add(Array.from({ length: 1 + random(4) }, () => pick(PARTS)()).join(''));
}
// Slow for their length. The first one is the slowest found by a random search, the second one was
// before some optimizations: `1` is in dates, common passwords and l33t words.
for (const password of [
  '|@[<z69!69!|x%%%%111148111511110411711741117154144401471111111411715111114711111114117151111021({5$+',
  '1o14411332211111191121113011191121113111322211112311111111111111111111112311111111111111111111111112',
  '1'.repeat(100),
  '1991120419'.repeat(10),
  '4@8({[<3691!|70$5+%2'.repeat(5),
  ('a'.repeat(49) + 'b').repeat(2),
  'correct horse battery staple '.repeat(4).slice(0, 100),
]) {
  passwords.add(password);
}
// Longer than what is taken into account by default. 10^400 does not fit in a number.
passwords.add(Array.from({ length: 25 }, () => pick(PARTS)()).join('').slice(0, 150));
passwords.add(Array.from({ length: 400 }, () => String.fromCharCode(97 + random(26))).join(''));

// Every property of a match but those that scoring adds, and the nested analysis of repeats.
const SCORED = [
  'guesses', 'guesses_log10', 'base_guesses', 'uppercase_variations', 'l33t_variations',
  'base_matches', 'regex_match',
];
const describe = (match) =>
  Object.fromEntries(Object.entries(match).filter(([key]) => !SCORED.includes(key)));

// The original looks words up in plain objects, so it finds the properties that all objects have,
// like `constructor`, in every dictionary and without a rank: do not reproduce this.
const isValid = (password) =>
  [password, [...password].reverse().join('')].every((p) => !/constructor|__proto__/i.test(p));

const results = [...passwords].filter(isValid).map((password, i) => {
  const user_inputs = i % 5 === 0 ? ['Alice', 'acme', 'qwerty'] : [];
  // before `zxcvbn`, which adds properties to the matches
  matching.set_user_input_dictionary(user_inputs.map((word) => word.toLowerCase()));
  const matches = matching.omnimatch(password).map(describe);
  const { guesses, score, feedback, crack_times_display, sequence } = zxcvbn(password, user_inputs);
  return JSON.stringify({
    password, user_inputs, guesses, score, feedback, crack_times_display,
    sequence: sequence.map(({ pattern, i, j, guesses }) => ({ pattern, i, j, guesses })),
    matches,
  });
});

const fixtures = path.join(root, 'tests', 'fixtures');
fs.mkdirSync(fixtures, { recursive: true });
fs.writeFileSync(path.join(fixtures, 'keyboards.json'), JSON.stringify(graphs) + '\n');
fs.writeFileSync(path.join(fixtures, 'results.jsonl'), results.join('\n') + '\n');
console.log(`${results.length} passwords, reference year ${REFERENCE_YEAR}`);
