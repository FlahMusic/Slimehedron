// ============================================================================================
//  HARMONY IN MOTION — the test dev-chordtest could not have caught.
//  chordtest drives advanceHarmony() in a tight loop. That proves the BRAIN advances, but with no
//  balls bouncing the note histogram stays empty, so it silently exercises the FALLBACK path (a fixed
//  progression) and never the melody-following roulette the app actually uses. It also never watched
//  the KEY move at all — the key journey fired every 64 bars, which at the default 80 BPM is 3.2
//  MINUTES, so "it stays in one chord and one scale forever" was a true report of a working feature
//  scheduled past anyone's patience.
//  This test therefore runs the REAL loop, with slime auto-play on, and asserts:
//    * the chord actually varies bar to bar
//    * the follower is LISTENING (histogram fed by real ball hits), not on the fallback loop
//    * the key genuinely travels, within the advertised number of bars
//    * every key move is a circle-of-fifths neighbour (+-7 semitones), never a random jump
//    * a hand-played chord steers the harmony
//    * locking the key stops the journey, and the lock can be released
//  Run: node dev-harmony.js        (needs a server on :8765 serving this folder)
// ============================================================================================
const {chromium}=require('playwright');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
const URL='http://127.0.0.1:8765/index.html';

(async()=>{const b=await require('./browser').launch();   // the shared launcher: finds Chrome anywhere, and keeps the 3D tank on the canvas renderer here
 const open=async(mode)=>{const ctx=await b.newContext({viewport:{width:1440,height:900}});const p=await ctx.newPage();
   const errs=[];p.on('pageerror',e=>{if(!/ServiceWorker/.test(e.message))errs.push(e.message.slice(0,80))});
   await p.goto(URL);await p.waitForTimeout(500);
   await p.click(`.modeCard[data-m="${mode}"]`);await p.waitForTimeout(2000);
   // TRANSPORT. Play opens silent and the band + slime arrive 400ms after the child's first touch;
   // studio waits for play. This suite used to measure a stopped clock and fail on every run.
   if(mode==='play'){await p.mouse.click(720,450);await p.waitForTimeout(1500);}
   else{await p.click('#playBtn');await p.waitForTimeout(600);}
   return {ctx,p,errs};};

 for(const mode of ['play','studio']){
  const L='['+mode+'] ';
  const {ctx,p,errs}=await open(mode);
  ok(await p.evaluate(()=>S.slimeMode),L+'slime auto-play is on by default');

  // ---- 1. a LIVE session: chords must move, and the follower must be listening ----
  await p.evaluate(()=>{S.bpm=240;});          // 1 bar = 1s, so 30s buys us 30 bars
  const live=await p.evaluate(async()=>{
    const log=[];
    for(let i=0;i<30;i++){await new Promise(r=>setTimeout(r,1000));
      let tot=0;const n=scaleObj().c.length;for(let k=0;k<n;k++)tot+=noteHisto[k];
      log.push({chord:curRootDeg,histo:tot,balls:balls.length,follow:_following});}
    return log;});
  const chords=[...new Set(live.map(x=>x.chord))];
  ok(chords.length>=3,L+'the chord genuinely moves in a live session ('+chords.length+' distinct over 30 bars: '+chords.join(',')+')');
  // the fallback threshold is 1.2; anything at or above it means the melody-following roulette is the
  // path actually being taken. Studio idles near 2.7, which is why the old bar of 3 kept tripping.
  // What matters is that the engine COMMITS. A quiet tank legitimately falls back to a progression; what
  // it must not do is flicker between the two strategies bar to bar, which is why the gate has
  // hysteresis (opens at 1.2, closes at 0.4). So: assert it is following, and that it stayed following.
  const minH=Math.min(...live.map(x=>x.histo));
  ok(minH>=0.4,L+'the tank never goes properly silent mid-session (histogram min '+minH.toFixed(1)+', gate closes at 0.4)');
  // A cold start has nothing to follow yet, so the first bars legitimately use the progression. The
  // property worth guarding is the HYSTERESIS one: once it commits to the melody it must not drop back.
  const first=live.findIndex(x=>x.follow);
  ok(first>=0&&first<=3,L+'the follower picks up the melody within the first few bars (bar '+first+')');
  const dropouts=live.slice(first).filter(x=>!x.follow).length;
  ok(dropouts===0,L+'and never flickers back onto the canned loop afterwards ('+dropouts+' dropouts over '+(live.length-first)+' bars)');
  // Balls die and respawn, so the tank is legitimately empty for a moment now and then. The thing that
  // matters is that it is not empty as a RULE — sampling one unlucky instant is a flaky test, not a bug.
  const withBalls=live.filter(x=>x.balls>0).length;
  // ...in studio. In play auto-notes are off and nothing drops a note before a touch (GLOSSARY, Auto-notes; Tap invite),
  // so an untouched play tank is empty by design: this used to expect play populated too (7-12 of 30, 2026-11-10)
  if(mode==='studio')ok(withBalls>=live.length*0.8,L+'the tank is populated throughout (balls present in '+withBalls+'/'+live.length+' samples)');
  // a fixed 4-bar loop is the signature of the fallback path — catch it explicitly
  const seq=live.map(x=>x.chord);
  let looped=true;for(let i=4;i<seq.length;i++)if(seq[i]!==seq[i%4]){looped=false;break;}
  ok(!looped,L+'the progression is not a fixed 4-bar loop repeating forever');

  // ---- 2. the KEY must travel, and travel by fifths ----
  const journey=await p.evaluate(()=>{
    const want=_keyJourneyBars();
    const roots=[S.root];_slimeBars=0;let moves=0,last=S.root+'|'+S.scale;
    // drive whole bars through the real brain; 8 journeys' worth. A journey step moves the KEY, or (in play)
    // takes the same home note to another scale and back, so count both kinds of move.
    for(let i=0;i<want*8;i++){advanceHarmony(i);if(S.root!==roots[roots.length-1])roots.push(S.root);
      const now=S.root+'|'+S.scale;if(now!==last){moves++;last=now;}}
    return {want,roots,moves,pinned:_keyPinned};});
  ok(journey.moves>=5,L+'the music travels ('+journey.moves+' key or scale moves over '+(journey.want*8)+' bars, expected ~8)');
  const steps=[];for(let i=1;i<journey.roots.length;i++){
    let d=Math.abs(journey.roots[i]-journey.roots[i-1])%12;d=Math.min(d,12-d);steps.push(d);}
  ok(steps.length>0&&steps.every(d=>d===5||d===7),
     L+'every key move is a circle-of-fifths neighbour, never a random jump (semitone steps: '+steps.join(',')+')');
  ok(journey.want>=16&&journey.want<=64,L+'the journey interval is sane ('+journey.want+' bars)');

  // and in WALL-CLOCK terms it has to be something a human will actually witness
  const secs=await p.evaluate(()=>{let sec=4*60/(S.bpm||80);try{sec=drumBar()*drumStepDur();}catch(e){}
    return {sec,bars:_keyJourneyBars()};});
  const wall=secs.sec*secs.bars;
  ok(wall<=140,L+'a key move lands within ~2 minutes at this tempo ('+wall.toFixed(0)+'s) — the old flat 64 bars was 192s at 80bpm');

  // ---- 3. THE LOCK: stops the journey, and can be released ----
  const lock=await p.evaluate(()=>{
    _keyPinned=false;_slimeBars=0;
    const start=S.root;
    _keyPinned=true;                              // as if the user picked a key by hand
    for(let i=0;i<_keyJourneyBars()*3;i++)advanceHarmony(i);
    const held=S.root;
    paintChordChip();
    const shows=document.body.classList.contains('keyPinned');
    document.getElementById('hdrChord').click();document.querySelector('#scaleSheet .ssTravel').click();  // the chip opens the scale sheet; its bottom button lets the slime travel (ADR 0018)
    const released=!_keyPinned;
    // count the moves, not start-vs-end: the walk is +-a fifth at random, so two moves can cancel out
    const seen=new Set([S.root+'|'+S.scale]);
    for(let i=0;i<_keyJourneyBars()*3;i++){advanceHarmony(i);seen.add(S.root+'|'+S.scale);}
    return {start,held,shows,released,after:S.root,keys:seen.size};});
  ok(lock.held===lock.start,L+'locking the key actually holds it ('+lock.start+' -> '+lock.held+')');
  ok(lock.shows,L+'and the app SHOWS it is locked, instead of just going quiet');
  ok(lock.released,L+'the travel button on the scale sheet releases the lock');
  ok(lock.keys>1,L+'after release the music travels again ('+lock.keys+' keys or scales visited from '+lock.held+')');

  // ---- 4. the CHORD FOLLOWER still steers from hand-played notes ----
  if(mode==='studio'){
    const f=await p.evaluate(()=>{
      S.slimeMode=true;manualNotes.length=0;
      [0,4,7].forEach(iv=>noteManual((snapToScale(S.root+5+iv)-S.root)*100)); // an F chord
      const want=manualRoot();advanceHarmony(0);const got=curRootDeg;
      manualNotes.length=0;return {want,got};});
    ok(f.got===f.want,L+'a hand-played chord steers the harmony even with slime on (root '+f.got+' == played '+f.want+')');}

  ok(errs.length===0,L+'no page errors'+(errs.length?': '+errs[0]:''));
  await ctx.close();}

 await b.close();
 console.log('\n'+(FAIL.length?FAIL.length+' FAILURE(S)':'harmony moves: chords, keys and the follower all live'));
 process.exit(FAIL.length?1:0);})();
