const fs = require("fs");
const rows = fs.readFileSync(process.argv[2],"utf8").trim().split(/\r?\n/).slice(1).map(s=>s.split(","));
if(rows.length!==12960) throw Error("incomplete");
for (const codec of ["h264","hevc","av1"]) {
    const pts = new Map();
    for (const mode of ["0","1","2"]) {
        const data = rows.filter(r=>r[0]===codec && r[2]===mode);
        for (let run=0;run<6;run++) {
            const frames = data.filter(r=>+r[1]===run);
            if(frames.length!==240) throw Error("missing frames");
            frames.forEach((r,i)=>{
                if (+r[3]!==60+i || !(+r[5]>0)) throw Error("invalid frame");
                if (pts.has(i)&&pts.get(i)!==r[4]) throw Error(codec+" PTS "+i+" "+pts.get(i)+" "+r[4]);
                pts.set(i,r[4]);
            });
        }
        const us=data.map(r=>+r[5]).sort((a,b)=>a-b);
        console.log(codec,mode,us.length,...[.5,.95,.99].map(p=>(us[Math.ceil(p*us.length)-1]/1000).toFixed(3)));
    }
}
