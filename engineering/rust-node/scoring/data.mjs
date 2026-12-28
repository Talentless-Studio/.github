// Made-up records: node data.mjs > data.txt. One line = one record, tags separated by "|". Every other line is scored against line 1.
let seed = 42
const rnd = () => { seed = (seed + 0x6D2B79F5) | 0; let t = Math.imul(seed ^ (seed >>> 15), 1 | seed); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296 }
const VOCAB = 5000, TAGS = 60, RECORDS = 601
const tag = i => `some tag with number ${i}`
const out = []
for (let p = 0; p < RECORDS; p++) {
  const has = new Set()
  while (has.size < TAGS) has.add(Math.floor(VOCAB * rnd() ** 3))   // popular tags are shared, rare ones are not
  out.push([...has].map(tag).join('|'))
}
console.log(out.join('\n'))
