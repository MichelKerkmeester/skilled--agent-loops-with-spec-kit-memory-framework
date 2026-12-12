const {findLoopCap}=require('/Users/michelkerkmeester/worktrees/public/673-dynamic-loop-mode/.skilled/skills/system-deep-loop/deep-loop/scripts/loop-patterns.cjs');
const cases=process.argv.slice(2).length?[]:[
'sixty one rounds','sixty−one rounds','sixty/one rounds','sixty, one rounds','sixty­one rounds','sixty‑one rounds','sixty－one rounds','sixty_one rounds','sixtyone rounds','twentyone rounds',
'one hundredandone rounds','a hundred rounds','one hundred rounds','a hundred and one rounds','one hundred and fifty rounds','a million and one rounds','four score and seven rounds',
'at most sixty-one rounds','Round cap: seventy five rounds','round cap: sixty-one rounds','Maximum of eighty one passes','SiXtY-OnE RoUnDs','ſixty-one rounds','ſeven rounds','Cap: ſix rounds',
'Cap: 1,000 rounds','Cap: 1 000 rounds','Cap: 1.000 rounds','Cap: 10,000 cycles','Cap: 2.5 rounds',
'Cap: sixty-one rounds; each round runs three review passes','Loop: rotation, seventy rounds, two passes each','the sixty-first round is the last','Round sixty-one is the last','Round 61 is the last',
'Cap: sixty-one rounds. Round three is the last','sixty-one review rounds','sixty one re-reviews','Cap: three-round','a 3-round cap',
'Phase one: three rounds','Phase one three rounds','step two, 5 rounds','one or two rounds','ninety\n-\none rounds'];
for(const c of cases)console.log(JSON.stringify(c).padEnd(62),findLoopCap(c));
// in-range sweep
const W=['zero','one','two','three','four','five','six','seven','eight','nine','ten','eleven','twelve','thirteen','fourteen','fifteen','sixteen','seventeen','eighteen','nineteen'];
const T={2:'twenty',3:'thirty',4:'forty',5:'fifty'};
function word(n){if(n<20)return [W[n]];const t=T[Math.floor(n/10)],u=n%10;if(!u)return [t];return ['-',' ','  ',' - ','‐','‑','‒','–','—','―',' ','\n'].map(s=>t+s+W[u]);}
const UNITS=['round','rounds','rotations','cycles','passes','generations','re-runs','reruns','re-reviews','review rounds','pass','generation'];
const BOUNDS=['','at most ','no more than ','up to ','maximum of ','cap at ','capped at ','cap of ','round cap: ','Cap: ','AT MOST '];
let bad=0,n=0;
for(let i=1;i<=59;i++)for(const w of [...word(i),String(i)])for(const u of UNITS)for(const b of BOUNDS){for(const ww of [w,w.toUpperCase(),w[0].toUpperCase()+w.slice(1)]){n++;const t='Loop: rotation. '+b+ww+' '+u+'.';const r=findLoopCap(t);if(r!==i){bad++;if(bad<10)console.log('BAD',JSON.stringify(t),r);}}}
for(let i=1;i<=59;i++)for(const w of [...word(i),String(i)])for(const u of ['Round','Generation','Pass','round'])for(const e of ['last','final']){n++;const t=u+' '+w+' is the '+e;const r=findLoopCap(t);if(r!==i){bad++;if(bad<20)console.log('BAD',JSON.stringify(t),r);}}
// out-of-range sweep words 60..99
const T2={6:'sixty',7:'seventy',8:'eighty',9:'ninety'};let oob=0,m=0;
for(let i=60;i<=99;i++){const t=T2[Math.floor(i/10)],u=i%10;const forms=u?['-',' ','–','—','‐',' - ','  '].map(s=>t+s+W[u]):[t];for(const f of forms)for(const b of BOUNDS)for(const unit of UNITS){m++;const s=b+f+' '+unit;const r=findLoopCap(s);if(r!==null){oob++;if(oob<10)console.log('OOB',JSON.stringify(s),r);}}}
console.log({inRangeChecked:n,bad,oobChecked:m,oob});
