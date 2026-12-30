const fs = require('fs');
const rows = fs.readFileSync(process.argv[2], 'utf8').trim().split(/\r?\n/).slice(1)
  .map(line => line.split(',')).filter(r=>r.length===8)
  .map(([codec,frame,method,decode,total,pre,submit])=>({
    codec:+codec,frame:+frame,method,total:+total,pre:+pre,submit:+submit,wait:decode-pre-submit
  }));
function pct(a,k,p) {
  const v=a.map(r=>r[k]).sort((a,b)=>a-b);
  return v[Math.ceil(v.length*p)-1];
}
console.log('codec method n total_p50/p95/p99 pre_p99 submit_p50/p99 wait_p99 slowest1%_median_pre/submit/wait block_p99 [us]');
for (const codec of [0,1,2]) for(const method of ['readback','before','after']) {
  const a=rows.filter(r=>r.codec===codec && r.method===method);
  if(!a.length) continue;
  const slow = a.filter(r=>r.total>=pct(a,'total',.99));
  const block = [0,1,2,3].map(i=>pct(a.filter(r=>Math.floor(r.frame/1440)===i),'total',.99));
  console.log(codec,method,a.length,...[.5,.95,.99].map(p=>pct(a,'total',p)),pct(a,'pre',.99),
    pct(a,'submit',.5),pct(a,'submit',.99),pct(a,'wait',.99).toFixed(1),
    ...['pre','submit','wait'].map(k=>pct(slow,k,.5).toFixed(1)),block.join('/'));
}
// Resample whole 240-frame passes together to retain shared stalls.
let seed = 812;
function draw() {
  seed = (Math.imul(1664525, seed) + 1013904223) >>> 0;
  return Math.floor(seed * 24 / 4294967296);
}
for (const codec of [0,1,2]) {
  const group = rows.filter(r=>r.codec===codec);
  if (group.length !== 5760) continue;
  const byMethod = ['readback','before','after'].map(method =>
    group.filter(r=>r.method===method).sort((a,b)=>b.total-a.total));
  const changes = [[],[]];
  for (let i=0; i<5000; i++) {
    const count = Array(24).fill(0);
    for(let j=0; j<24; j++) count[draw()]++;
    const q = byMethod.map(sorted=>{
      let rank = 20; // 1920 - ceil(1920 * .99) + 1
      for (const r of sorted) {
        rank -= count[Math.floor(r.frame/240)];
        if(rank <= 0) return r.total;
      }
    });
    for(let k=0;k<2;k++) changes[k].push(q[2]-q[k]);
  }
  for(let k=0;k<2;k++) {
    const a = changes[k].sort((x,y)=>x-y);
    console.log(codec,'p99 after minus',k?'before':'readback','95% block bootstrap [us]',
      a[124].toFixed(1), a[4874].toFixed(1));
  }
}
