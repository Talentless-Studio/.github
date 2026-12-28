// The same scoring three times: tags as strings, tags as numbers with float weights, tags as numbers with whole weights. node bench.mjs data.txt
import { readFileSync } from 'node:fs'
const people = readFileSync(process.argv[2], 'utf8').trim().split('\n').map(l => l.split('|'))
const count = new Map()
for (const p of people) for (const t of p) count.set(t, (count.get(t) ?? 0) + 1)
const weight = new Map([...count].map(([t, n]) => [t, Math.floor(100000 / n)]))   // a rare match is worth more

const [me, ...others] = people
const mine = new Set(me)
function strings() {
  let sum = 0
  for (const p of others) for (const t of p) if (mine.has(t)) sum += weight.get(t)
  return sum
}

const id = new Map([...count.keys()].map((t, i) => [t, i]))
const nums = others.map(p => Int32Array.from(p, t => id.get(t)))
const floats = new Float64Array(id.size), wholes = new Int32Array(id.size)
for (const t of me) floats[id.get(t)] = wholes[id.get(t)] = weight.get(t)
// two copies on purpose: one shared function would see both array types
function numbersFloat() {
  let sum = 0
  for (const p of nums) for (let i = 0; i < p.length; i++) sum += floats[p[i]]
  return sum
}
function numbersWhole() {
  let sum = 0
  for (const p of nums) for (let i = 0; i < p.length; i++) sum += wholes[p[i]]
  return sum
}

for (const [name, f] of [['strings', strings], ['numbers, float weights', numbersFloat], ['numbers, whole weights', numbersWhole]]) {
  let sum = 0
  for (let i = 0; i < 500; i++) sum = f()
  const us = []
  for (let r = 0; r < 11; r++) { const t = process.hrtime.bigint(); for (let i = 0; i < 300; i++) sum = f(); us.push(Number(process.hrtime.bigint() - t) / 3e5) }
  us.sort((a, b) => a - b)
  console.log(`node ${process.versions.node}\t${name}\t${us[5].toFixed(1)}\t${us[0].toFixed(1)}\t${us[10].toFixed(1)}\t${sum}`)
}
