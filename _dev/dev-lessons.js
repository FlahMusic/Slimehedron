// ============================================================================================
//  LESSON TEST — every lesson must (a) show its instruction and NEVER speak it, and (b) actually END.
//    * the lessons used to read every line aloud (speechSynthesis). Flah 2026-11-03: "atrocious", a different voice on
//      every device, and it talked over the sound to judge. So: no voice at all, the words on screen (ticket 06)
//    * no unit had a finish: the drill ran forever and never said "you did it"
//  Run: node dev-lessons.js
// ============================================================================================
const {launch}=require('./browser');   // one place decides where Chromium is - see _dev/browser.js
const fs=require('fs');
const FAIL=[];const ok=(c,m)=>{console.log((c?'  PASS  ':'  FAIL  ')+m);if(!c)FAIL.push(m);};
// The explore screen comes first now (Orff stage two): a lesson opens with its notes playable and
// nothing scored, and the child presses "ask me questions" when they are ready. A driver has to do
// the same thing a child does. Pressing it when it is not there is a no-op, so this is safe to call
// after opening any unit.
const askQuestions=async(page)=>{
  try{await page.evaluate(()=>{ if(window._lab_ready)window._lab_ready(); });}catch(e){}
  // WAIT FOR THE QUESTION, not for a guessed number of milliseconds. A roaming lesson sounds the
  // tonic first and only plays the question ~820ms later, so a fixed short wait read the screen
  // mid-anchor and made a working lesson look like it had asked an unanswerable one-note question.
  for(let i=0;i<40;i++){
    // Poll ONLY for a real question. An earlier version also broke out when the ready button had
    // gone, which is true the instant the gate opens - so it read the screen 344ms before the
    // anchored question actually sounded and a working lesson looked like it asked a one-note
    // question with no answer.
    const asked=await page.evaluate(()=>{
      try{ return window._labHintDeg!=null||window._labExpect!=null; }catch(e){return false;}
    }).catch(()=>false);
    if(asked)break;
    await page.waitForTimeout(60);
  }
  await page.waitForTimeout(900);   // a roaming lesson sounds the tonic, THEN the question 820ms later
};


// --- static guard first: a new unit added without an ending is caught here, not in the field ---
const src=fs.readFileSync('learn2.js','utf8');
// de-duped: the per-block improvise screens appear twice in the source - once as a registry row
// and once inside the run:()=>jamUnit({id:...}) that row calls - and running each unit twice is
// 20 wasted browser minutes, not a second opinion.
const ids=[...new Set([...src.matchAll(/\{id:'([a-z0-9]+)',[^}]*?tier:'(lesson|game|practice)'/g)].map(m=>m[1]))];   // parts run inside their lesson
ok(ids.length>=7,'found the unit list ('+ids.length+' units)');

// --- THE ADVERTISED NUMBER MUST BE THE REAL NUMBER ------------------------------------------
// The store listing, the page description and the teacher page each carried a hand-typed lesson
// count. Lessons were added and nobody retyped them: the app shipped claiming 17 while running 23,
// and the teacher page said 19. A parent counts. So the count is asserted, not remembered.
{
  const tiers={};
  for(const m of src.matchAll(/\{id:'([a-z]+)'[^}]*?tier:'(lesson|practice|game)'/g))
    tiers[m[2]]=(tiers[m[2]]||0)+1;
  const real=tiers.lesson||0;
  ok(real>0,'the curriculum reports a lesson count ('+real+' numbered lessons, '+(tiers.game||0)+' games, '+(tiers.practice||0)+' practice)');
  for(const f of ['manifest.json','index.html','teachers/index.html']){
    let txt=''; try{txt=fs.readFileSync(f,'utf8');}catch(e){}
    const claims=[...txt.matchAll(/(\d+)\s+(?:music |numbered )?lessons?/g)].map(m=>+m[1]);
    const wrong=claims.filter(n=>n!==real);
    ok(wrong.length===0, f+' advertises the real number of lessons'+
      (wrong.length?' (says '+[...new Set(wrong)].join('/')+', actually '+real+')':' ('+real+')'));
  }
}
// A unit reaches an ending either by calling finish() itself, or by running on one of the three shared
// controllers, which finish for it. Checking only for the literal call encoded the OLD architecture and
// failed the moment the lessons were refactored. The controllers are: ladderUnit (find the note),
// readUnit (read the bar) and choiceUnit (two big buttons). Helpers that wrap one of them count too.
const HELPERS=['scaleLadder'];
for(const h of HELPERS)
  ok(new RegExp("function "+h+"\\([\\s\\S]{0,900}?(pitchUnit|ladderUnit)\\(").test(src),
     "the shared helper "+h+"() runs on a controller that finishes, so everything it wraps reaches an ending");
// readUnit is the FOURTH controller: the reading lessons (count the bar, play a song) are two thin
// wrappers over it. Prove it finishes before accepting anything that runs on it.
// Read the ACTUAL function body instead of guessing a character budget. This was
// /function choiceUnit\([\s\S]{0,4200}?finish\(cfg\.id/ - adding an explore screen to choiceUnit
// pushed finish() past 4200 characters and the guard failed on working code. A brace-matched body
// cannot rot that way.
const bodyOf=(name)=>{
  const i=src.indexOf('function '+name+'(');
  if(i<0)return '';
  let d=0,started=false;
  for(let k=i;k<src.length;k++){
    const ch=src[k];
    if(ch==='{'){d++;started=true;}
    else if(ch==='}'){d--;if(started&&d===0)return src.slice(i,k+1);}
  }
  return src.slice(i);
};
for(const c of ['readUnit','choiceUnit'])
  ok(/finish\(cfg\.id/.test(bodyOf(c)),
     'the shared controller '+c+'() calls finish(), so the lessons on it reach an ending');
// jamUnit is the fifth controller. One improvise screen per block - same code, a different set of
// notes handed out - so it finishes with the id it was GIVEN, not a literal. Prove it finishes once,
// then every block's Your Turn is covered.
ok(/finish\(ID,/.test(bodyOf('jamUnit')),
   "the shared improvise screen jamUnit() calls finish(), so every block's Your Turn reaches an ending");
// and the engine every lesson USED to run on must stay gone -- two renderers means two sets of copy
ok(!/function pitchUnit\(/.test(src),'the retired tank engine is not still in the file');

// --- NO CONSERVATORY TERMS ON THE CARDS -------------------------------------------------------
// The cards said Note Duration, Measures and Time, The Relative Minor, Melodic Direction. That is a
// syllabus index, on buttons for children who may not read yet. The card says what HAPPENS; the
// theory word lives in the SUBTITLE, where a parent or teacher finds it and a child is not asked to
// read it. Renaming the lessons once is easy; this is what stops one creeping back.
{
  const JARGON=/\b(duration|measures?\b|relative minor|melodic direction|dynamics|tonic|interval|pentatonic|aeolian|dorian|mixolydian|modes?\b|the staff|tempo|pitch\b|syllables?)\b/i;
  const titles=[...src.matchAll(/\b([ug]_[a-z0-9]+):'((?:[^'\\]|\\.)*)'/g)]
    .filter(m=>!/Sub$/.test(m[1]))
    .map(m=>({key:m[1],text:m[2]}));
  ok(titles.length>=24,'found the card titles ('+titles.length+')');
  const offenders=titles.filter(t=>JARGON.test(t.text));
  ok(offenders.length===0,'no card title is a textbook heading'
    +(offenders.length?': '+offenders.map(o=>'"'+o.text+'" ('+o.key+')').join(', '):''));
  // and the theory words should still EXIST, in the subtitles, for the grown-ups
  const subs=[...src.matchAll(/\b[ug]_[a-z0-9]+Sub:'((?:[^'\\]|\\.)*)'/g)].map(m=>m[1]).join(' | ');
  const kept=['tonic','pentatonic','relative minor','interval','dynamics','tempo','staff','duration'];
  const lost=kept.filter(w=>!new RegExp(w,'i').test(subs));
  ok(lost.length===0,'and the theory words are still there for a teacher, in the subtitles'
    +(lost.length?' (missing: '+lost.join(', ')+')':''));
}
const CTRL='(ladderUnit|readUnit|choiceUnit)';
const viaHelper=(id)=>HELPERS.some(h=>new RegExp(h+"\\('"+id+"'").test(src));
// 'review' is a SHELF, not a drill: it lists the lessons that are ready to play again and tapping
// one re-runs that lesson. A menu has no ending of its own and should not have one - what matters is
// that everything it OFFERS does, which is every lesson, asserted below. It used to run every due
// lesson on the pitch ladder, so a rhythm or staff lesson came back as "find the note".
const MENUS=['review'];
for(const id of ids){
  if(MENUS.indexOf(id)>=0){
    ok(new RegExp("function reviewUnit[\\s\\S]{0,2600}?data-a2=\"unit\"").test(src),
       "unit '"+id+"' is a menu that hands off to real lessons, so its endings are theirs");
    continue;}
  ok(new RegExp("finish\\('"+id+"'").test(src)
    ||new RegExp("id:'"+id+"'[\\s\\S]{0,400}?"+CTRL+"|"+CTRL+"\\(\\{[\\s\\S]{0,160}?id:'"+id+"'").test(src)
    ||new RegExp("jamUnit\\(\\{[^}]{0,160}?id:'"+id+"'").test(src)
    ||(/finish\(ID,/.test(bodyOf('insidePad'))&&new RegExp("insidePad\\('"+id+"'").test(src))   // the two parts of Inside a Sound
    ||viaHelper(id),
  "unit '"+id+"' reaches an ending (its own finish(), a shared controller, or a helper that uses one)");}

(async()=>{const b=await launch();
 const ctx=await b.newContext({viewport:{width:1280,height:860}});const p=await ctx.newPage();
 const errs=[];p.on('pageerror',e=>{if(!/ServiceWorker/.test(e.message))errs.push(e.message)});
 // stub the voice BEFORE the page's scripts run, and record every line it is asked to say: there must be none
 await p.addInitScript(()=>{
   window.__said=[];
   class U{constructor(t){this.text=t;}}
   window.SpeechSynthesisUtterance=U;
   // window.speechSynthesis is a READ-ONLY accessor in Chromium: a plain assignment silently does
   // nothing and the real (voiceless, headless) engine keeps the calls. defineProperty is required.
   Object.defineProperty(window,'speechSynthesis',{configurable:true,
     value:{speak:u=>window.__said.push(String(u.text)),cancel:()=>{},getVoices:()=>[]}});
 });
 await p.goto('file://'+process.cwd()+'/index.html');await p.waitForTimeout(400);
 await p.click('.modeCard[data-m="learn"]');await p.waitForTimeout(1200);

 const open=async(id)=>{await p.click(`.uCard[data-u="${id}"]`);await p.waitForTimeout(900);await askQuestions(p);};
 const doneUp=()=>p.evaluate(()=>!!document.querySelector('.lgDone'));  // the ending is on the lesson's own screen now
 const home=async()=>{await p.evaluate(()=>window.LEARN2.home());await p.waitForTimeout(500);};

 for(const id of ids){
   await home();
   await p.evaluate(()=>window.__said=[]);
   await open(id);
   const said=await p.evaluate(()=>window.__said.slice());
   const line=await p.evaluate(()=>[...document.querySelectorAll('#learnOverlay .lgSay,#learnOverlay .lgDo,#learnOverlay h3')].map(e=>e.textContent.trim()).join(' ').trim());
   ok(said.length===0,"'"+id+"' never speaks"+(said[0]?' (said "'+said[0].slice(0,54)+'")':''));
   ok(line.length>8,"'"+id+"' shows its instruction on screen ("+line.slice(0,54)+")");
   const hasSpk=await p.evaluate(()=>!!document.querySelector('.labSpk,[data-a2="say"],[data-a2="voice"]'));
   ok(!hasSpk,"'"+id+"' has no voice buttons left");
 }

 // --- drive each unit to its ending -------------------------------------------------------
 const strikeDeg=(d)=>p.evaluate(dd=>{const i=edges.findIndex(e=>e.deg===dd);if(i>=0)LAB.strike(i);},d);

 // BEAT: tap fast; a tap inside the window counts, one outside just resets the run (no scolding)
 await home();await open('pulse');
 // BEAT is a TIMED lesson now: it wants eight taps in a row inside a window of +/-30% of a beat,
 // so hammering the hook cannot pass it any more — and must not be able to. The lesson publishes the
 // audio-clock time of the next beat; this taps ON it, the way a child would.
 for(let i=0;i<120&&!(await doneUp());i++){
   const wait=await p.evaluate(()=>{ if(typeof AC==='undefined'||!AC||window._labNextBeat==null)return 120;
     return Math.max(4,(window._labNextBeat-AC.currentTime)*1000);});
   await p.waitForTimeout(Math.min(1200,wait));
   await p.evaluate(()=>window._lab_tap&&window._lab_tap());}
 ok(await doneUp(),'BEAT ends with a "you did it" card');

 // HIGH & LOW / UP OR DOWN: answer both ways each round; one of them is right
 // These answer by CHIP, not by striking a wall. They are now mastery-gated at 80%, so a driver that
 // guesses 50/50 will (correctly) loop forever — it has to actually answer right. window._labExpect
 // carries the expected answer for exactly this purpose.
 // up/down runs on the same two-choice screen as bright/dark now, so it answers the same way
 // ANSWER WHATEVER IS ASKED: a lesson with a part 2 (ADR 0014) changes screens mid-run (high -> up or down, home ->
 // find home, chords -> intervals), so one driver answers a ready button, a choice or a rung, whichever is there.
 const answer=()=>p.evaluate(()=>{const pd=el=>el.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));
   const rd=document.querySelector('#learnOverlay [data-lg="ready"]');if(rd){pd(rd);return 'ready';}
   const e=window._labExpect,c=e!=null&&document.querySelector('#learnOverlay [data-ch="'+e+'"]');if(c){pd(c);return 'ch';}
   const d=window._labHintDeg,r=d!=null&&document.querySelector('#learnOverlay .lgRung[data-deg="'+d+'"]');if(r){pd(r);return 'rung';}return null;});
 for(const id of ['tempo','chords','modes']){   // tempo runs dynamics and chords intervals as part 2; the newer ones: dev-road
   await home();await open(id);
   for(let i=0;i<160&&!(await doneUp());i++){const a=await answer();await p.waitForTimeout(a?700:250);}
   ok(await doneUp(),id.toUpperCase()+' ends with a "you did it" card');}

 // HOME + FIND HOME: land on the tonic (degree 0 in the pentatonic the lessons now use)
 for(const id of ['home']){   // find home runs as its part 2
   await home();await open(id);
   for(let i=0;i<120&&!(await doneUp());i++){const a=await answer();await p.waitForTimeout(a?900:250);}
   ok(await doneUp(),id.toUpperCase()+' ends with a "you did it" card');}

 // the new hint-driven pitch lessons: so-mi, +la, all five
 // sayplay plays a pattern then wants it back, one syllable at a time, following the hint.
 // sayplay is the long one: each rep plays a whole four-syllable pattern AT you before asking for it
 // back, so it needs a bigger budget than a single-note lesson. That is the repetition, not a stall.
 // the LADDER lessons answer by tapping a rung, and the lesson publishes which one it wants.
 for(const id of ['high','notes','newhome','majorscale','minorscale']){
   await home();await open(id);
   for(let i=0;i<200&&!(await doneUp());i++){const a=await answer();await p.waitForTimeout(a?700:200);}   // high runs up or down as its part 2
   ok(await doneUp(),id.toUpperCase()+' ends with a "you did it" card');}

 // INTERVALS runs as part 2 of chords now (above)

 // REST DURATION: play the notes, stay silent on the rests. dev-rest.js proves the silence MATTERS;
 // this just proves the lesson terminates like every other one.
 for(const RID of ['rest','split']){
  await home();   // (rest is part 2 of How Long since ADR 0018, never on the map: opened as a link opens it)
  if(RID==='rest'){await p.evaluate(()=>{window.__deepLesson='rest';LEARN2.enter();});await p.waitForTimeout(900);await askQuestions(p);}else await open(RID);let tapped='';   // one tap a note: the units judge extra taps now (they used to be free)
  for(let i=0;i<700&&!(await doneUp());i++){
    const r=await p.evaluate(()=>{
      if(typeof AC==='undefined'||!AC||window._labReadAt==null)return null;
      const c=[...document.querySelectorAll('.lgCell')][window._labReadIdx];
      return {wait:(window._labReadAt-AC.currentTime)*1000,rest:!!(c&&c.classList.contains('rest')),key:window._labReadT0+':'+window._labReadIdx};});
    if(!r){await p.waitForTimeout(80);continue;}
    if(r.key===tapped){await p.waitForTimeout(60);continue;}
    if(r.wait>0)await p.waitForTimeout(Math.min(700,r.wait));
    if(r.wait>700)continue;   // not there yet: look again
    tapped=r.key;if(!r.rest)await p.evaluate(()=>window._lab_tap&&window._lab_tap());
    await p.waitForTimeout(90);}
  ok(await doneUp(),RID.toUpperCase()+' ends with a "you did it" card');}

 // THE STAFF: read the note, press its letter.
 {await home();await open('staff');
  for(let i=0;i<140&&!(await doneUp());i++){
    await p.evaluate(()=>{const st=window._labHintDeg;
      const h=(st!=null)&&document.querySelector('.stKey[data-st="'+st+'"]');
      if(h)h.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));});
    await p.waitForTimeout(300);}
  ok(await doneUp(),'STAFF ends with a "you did it" card');}

 // READING A MELODY: read the phrase off the stave and play it on the letter keys.
 {await home();await open('melody');
  for(let i=0;i<220&&!(await doneUp());i++){
    await p.evaluate(()=>{
      const heads=[...document.querySelectorAll('.stNote.now ellipse')];
      if(!heads.length)return;
      const lines=[...document.querySelectorAll('.stLine')].map(l=>+l.getAttribute('y1')).sort((a,b)=>a-b);
      const half=(lines[1]-lines[0])/2;
      const st=Math.round((lines[4]-(+heads[0].getAttribute('cy')))/half)+2;
      const k=document.querySelector('.stKey[data-st="'+st+'"]');
      if(k)k.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));});
    await p.waitForTimeout(280);}
  ok(await doneUp(),'MELODY ends with a "you did it" card');}

 // BRIGHT AND DARK answers with two big buttons; the lesson publishes which one is right.
 {await home();await open('brightdark');
  for(let i=0;i<120&&!(await doneUp());i++){
    const w=await p.evaluate(()=>window._labExpect);
    await p.evaluate(ww=>{const b=document.querySelector('[data-ch="'+(ww||'bright')+'"]');
      if(b)b.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));},w);
    await p.waitForTimeout(300);}
  ok(await doneUp(),'BRIGHTDARK ends with a "you did it" card');}

 // COPY THE BEAT: listen (the driver presses it), wait for the beat to finish, put the hits on the grid, check
 for(const id of ['sayplay']){
   await home();await open(id);
   for(let i=0;i<200&&!(await doneUp());i++){
     const st=await p.evaluate(()=>window._labGeState?window._labGeState():null);
     if(!st||st.playing){await p.waitForTimeout(250);continue;}
     const done=await p.evaluate(()=>{const pat=window._labGePat,mine=window._labGeMine&&window._labGeMine();if(!pat||!mine)return false;
       const tap=el=>el.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true}));
       if(document.querySelector('.lgListen.go'))return false;
       for(const v of ['K','s','h'])for(let k=0;k<4;k++)if(!!pat[v][k]!==!!mine[v][k]){const c=document.querySelector('[data-ge="'+v+k+'"]');if(c)tap(c);}
       const ck=document.querySelector('[data-gek="check"]');if(ck)tap(ck);return true;});
     await p.waitForTimeout(done?1300:250);}
   ok(await doneUp(),id.toUpperCase()+' ends with a "you did it" card');}

 // STEP OR SKIP: two buttons now (logic pass); answer what was asked
 await home();await open('steps');
 for(let i=0;i<220&&!(await doneUp());i++){
   const v=await p.evaluate(()=>window._labExpect);
   if(v==null){await p.waitForTimeout(200);continue;}
   await p.evaluate(vv=>{const c=document.querySelector('[data-ch="'+vv+'"]');
     if(c)c.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));},v);
   await p.waitForTimeout(1100);}
 ok(await doneUp(),'STEPS ends with a "you did it" card');

 // ECHO: the game names its own next target (window._labHintDeg); follow it
 await home();await open('echo');
 // the phrase grows 2 -> 5 notes and it PLAYS to you between turns, so this has to be patient:
 // while the hint is null the game is still singing, and striking then would count as a wrong answer.
 // the phrase grows 2 -> 5 notes and PLAYS to you between turns; striking while it is still singing
 // counts as a wrong answer and restarts the phrase, so this has to wait the game out rather than race it.
 for(let i=0;i<400&&!(await doneUp());i++){
   const d=await p.evaluate(()=>window._labHintDeg);
   if(d==null){await p.waitForTimeout(300);continue;}
   const hit=await p.evaluate(dd=>{const r=document.querySelector('.lgRung[data-deg="'+dd+'"]');
     if(!r)return false; r.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true}));return true;},d);
   await p.waitForTimeout(hit?260:300);}
 ok(await doneUp(),'ECHO ends with a "you did it" card');

 // the ending must offer a way onward, not a dead end
 const doors=await p.evaluate(()=>[...document.querySelectorAll('.lgStage [data-a2]')].map(e=>e.dataset.a2));
 ok(doors.includes('home'),'the ending offers a way back to the lessons list');
 ok(doors.includes('again'),'the ending offers "do it again"');

 ok(errs.length===0,'no page errors'+(errs.length?': '+errs[0]:''));
 ok((await p.evaluate(()=>window.__said.length))===0,'nothing was spoken while every unit was driven to its end');
 await ctx.close();await b.close();
 console.log('\n'+(FAIL.length?FAIL.length+' FAILURE(S)':'no lesson speaks, and every lesson ends'));
 process.exit(FAIL.length?1:0);})();
