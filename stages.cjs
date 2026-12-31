const fs = require("fs");
const rows = fs.readFileSync(process.argv[2],"utf8").trim().split(/\r?\n/).slice(1).map(s=>s.split(","));
console.log("codec mode slowest5% median decode, submit, wait (ms)");
for(const codec of ["h264","hevc","av1"])for(const mode of ["1","2"]){
    const a=rows.filter(r=>r[0]===codec && r[2]===mode).sort((a,b)=>b[5]-a[5]);
    if(a.length!==1440 || a.some(r=>!(+r[7]>0 && +r[8]>0)))throw Error("invalid stages");
    const tail=a.slice(0,72);
    console.log(codec,mode,...[6,7,8].map(i=>(tail.map(r=>+r[i]).sort((a,b)=>a-b)[35]/1000).toFixed(3)));
}
