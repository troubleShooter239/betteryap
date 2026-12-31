const fs = require("fs");
const rows = fs.readFileSync(process.argv[2],"utf8").trim().split(/\r?\n/).slice(1).map(s=>s.split(","));
const pct = (a,p)=> (a[Math.ceil(a.length*p)-1]/1000).toFixed(3);
console.log("codec mode published missed early prepared shared unseen p50 p95 p99 max run-p95 (ms)");
for (const codec of ["h264","hevc","av1"]) for(const mode of ["A","B"]){
    const a=rows.filter(r=>r[0]===codec && r[2]===mode && +r[3]>=1000);
    const runs=[];
    for (let run=0; run<8; run++){
        if ("ABBABAAB"[run]!==mode) continue;
        const b=a.filter(r=>+r[1]===run);
        if (b.length<180 || b.some((r,i)=> i && +b[i-1][3]>=+r[3])) throw Error("bad pass "+codec+" "+run);
        runs.push(pct(b.map(r=>+r[4]).sort((a,b)=>a-b),.95));
    }
    const us=a.map(r=>+r[4]).sort((a,b)=>a-b);
    console.log(codec,mode,a.length,960-a.length,us.filter(x=>x<0).length,
        a.filter(r=>r[5]==="true").length,a.filter(r=>r[6]==="yes").length,a.filter(r=>r[6]==="miss").length,
        ...[.5,.95,.99,1].map(p=>pct(us,p)),runs.join("/"));
}
