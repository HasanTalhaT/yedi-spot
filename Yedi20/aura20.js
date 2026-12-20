'use strict';
(()=>{
 const $=id=>document.getElementById(id),root=$('pilot17'),canvas=$('aura20'),ctx=canvas.getContext('2d');
 const text=(id,v)=>{if($(id).textContent!==v)$(id).textContent=v};
 const coins={BTC:['₿','#ed9219'],ETH:['♦','#687ded'],SOL:['≋','#6c35c7'],XRP:['×','#21304b'],BNB:['◈','#d59b00'],DOGE:['Ð','#bd8924']};
 const boxes=[...$('checks13').querySelectorAll('input')];
 for(const box of boxes){
  const [symbol,color]=coins[box.id.slice(4)],badge=document.createElement('span');
  badge.setAttribute('aria-hidden','true');badge.className='coin20';badge.style.setProperty('--coin',color);badge.textContent=symbol;box.parentNode.prepend(badge);
 }
 const selected=()=>boxes.filter(b=>b.checked).map(b=>b.id.slice(4));
 let n=0;
 function mix(){
  const keys=selected();n=keys.length;
  $('mix20').replaceChildren(...keys.map(k=>{const item=document.createElement('span');item.style.background=coins[k][1];return item}));
  motion();
 }
 $('checks13').addEventListener('change',mix);$('selectAll13').addEventListener('click',mix);

 const reduced=matchMedia('(prefers-reduced-motion: reduce)');
 let time=0,until=0,frame=0,last=0,aim=0,tilt=0;
 reduced.addEventListener('change',motion);
 root.addEventListener('pointermove',e=>{const b=root.getBoundingClientRect();aim=((e.clientX-b.left)/b.width-.5)*1.4});
 root.addEventListener('pointerleave',()=>aim=0);
 const pi=Math.PI,tau=pi*2;
 function render(t){
  if(!ctx||root.closest('[hidden]'))return;
  const w=canvas.clientWidth,h=canvas.clientHeight,d=Math.min(1.6,window.devicePixelRatio||1);
  if(!w||!h)return;
  if(canvas.width!==Math.round(w*d)||canvas.height!==Math.round(h*d)){canvas.width=Math.round(w*d);canvas.height=Math.round(h*d)}
  ctx.setTransform(d,0,0,d,0,0);ctx.clearRect(0,0,w,h);
  const x0=w*(w<680?.83:.786),y0=h*.5,R=Math.min(w*.185,h*.373,102);
  tilt+=(aim-tilt)*.08;
  ctx.globalCompositeOperation='lighter';
  const glow=ctx.createRadialGradient(x0,y0,0,x0,y0,R*2.3);
  glow.addColorStop(0,'#773ccc70');glow.addColorStop(.55,'#3b37ee45');glow.addColorStop(1,'#26196600');
  ctx.fillStyle=glow;ctx.fillRect(0,0,w,h);
  for(let i=0;i<132;i++){
   const x=w*(.36+.64*((i*73)%137)/137),y=h*((i*59)%139)/139;
   ctx.fillStyle='rgba(185,211,255,'+(.24+.21*Math.sin(i+t))+')';ctx.fillRect(x,y,i%5?1:2,i%5?1:2);
  }
  for(let j=0;j<32;j++){
   ctx.beginPath();
   for(let i=0;i<=120;i++){
    const u=i/120,x=w*(.22+u*.8),y=y0+R*(.52*Math.sin(u*7+.045*j+t*.39)+.43*Math.cos(6*u-j*.031+t*.26)+.023*j-.16);
    if(!i)ctx.moveTo(x,y);else ctx.lineTo(x,y);
   }
   const grad=ctx.createLinearGradient(.22*w,0,w,0);
   grad.addColorStop(0,'#493cfe00');grad.addColorStop(.45,'#8254fe2b');grad.addColorStop(1,'#46cafe30');
   ctx.strokeStyle=grad;ctx.lineWidth=.75;ctx.stroke();
  }
  ctx.save();ctx.translate(x0,y0);ctx.rotate(-.42+tilt*.22);
  for(let b=0;b<3;b++){
   ctx.beginPath();ctx.ellipse(0,0,R*(1.67+.13*b),R*(.59+.04*b),b*.17,0,tau);
   ctx.strokeStyle='rgba(159,201,255,.18)';ctx.stroke();
  }
  // Project a moving, rippled shell into thin light filaments.
  for(let j=0;j<92;j++){
   const v=j/92*tau+t*.18+tilt*.22;
   ctx.beginPath();
   for(let i=0;i<=128;i++){
    const u=i/128*tau,r=R*(.89+.095*Math.cos(3*u+t+v)+.055*Math.sin(5*u-2*v+t*.5));
    const x=r*Math.cos(u),y=r*Math.sin(u)*Math.cos(v),z=r*Math.sin(u)*Math.sin(v);
    const a=.41*Math.sin(t*.51+u*2)+.34+tilt*.36;
    const xx=x*Math.cos(a)-z*Math.sin(a),zz=x*Math.sin(a)+z*Math.cos(a);
    const yy=y*.88-zz*.47;
    if(!i)ctx.moveTo(xx,yy);else ctx.lineTo(xx,yy);
   }
   const c=ctx.createLinearGradient(-R,-R,R,R);
   c.addColorStop(0,'#fea7ef99');c.addColorStop(.28,'#b24df594');c.addColorStop(.53,'#4733ce52');c.addColorStop(.78,'#00cdfaa6');c.addColorStop(1,'#69ffe580');
   ctx.strokeStyle=c;ctx.lineWidth=.75;ctx.stroke();
  }
  for(let j=0;j<n;j++){
   const u=j*tau/n+t*.25+tilt*.3,rot=(j%3)*.17,xx=R*(1.67+.13*(j%3))*Math.cos(u),yy=R*(.59+.04*(j%3))*Math.sin(u);
   const x=xx*Math.cos(rot)-yy*Math.sin(rot),y=xx*Math.sin(rot)+yy*Math.cos(rot);
   const light=ctx.createRadialGradient(x,y,0,x,y,10);
   light.addColorStop(0,'white');light.addColorStop(.2,'#c3faff');light.addColorStop(1,'#399dff00');
   ctx.fillStyle=light;ctx.fillRect(x-10,y-10,20,20);
  }
  ctx.restore();ctx.globalCompositeOperation='source-over';
 }
 function loop(now){
  if(now>=until||reduced.matches||document.hidden||$('plan').hidden){frame=0;return}
  if(now-last>40){time+=Math.min(75,now-last)*.001*(root.classList.contains('on17')?1.45:1);last=now;render(time)}
  frame=requestAnimationFrame(loop);
 }
 function motion(){

  until=performance.now()+2600;
  render(time);if(!frame&&!reduced.matches)frame=requestAnimationFrame(loop);
 }

 window.addEventListener('hashchange',motion);document.addEventListener('visibilitychange',motion);
 new ResizeObserver(()=>render(time)).observe(root);mix();motion();
 function detail(){
  const open=!$('reason20').hidden,on=root.classList.contains('on17');
  text('explain20',open?'Kapat':on?'Neden?':'Nasıl çalışır?');if(!open)return;
  const live=$('live17').checked,issue=['system18','alert18','planNotice'].map(k=>$(k).hidden?'':$(k).textContent).find(Boolean);
  text('what20',issue?'Kontrol gerekli':on?$('title17').textContent:'Planın nasıl çalışır?');
  const why=issue||(on&&$('verdict19').textContent?$('verdict19').textContent+' ':'')+(live?'Alım için ayrıca hesap, fiyat ve günlük risk kontrolleri gerekir.':'Gerçek para kapalı. Başlat, bu planı piyasa verileriyle sınar.');
  text('answer20',why);
  const parts=[$('share13').textContent,'En fazla '+Math.min(2,n,+$('slots14').value)+' pozisyon','Günlük eşik '+$('limit19').textContent];
  if($('stages20').dataset.state!==parts.join('|')){
   $('stages20').dataset.state=parts.join('|');
   $('stages20').replaceChildren(...parts.map(v=>{const el=document.createElement('span');el.textContent=v;return el}));
  }
 }
 $('explain20').onclick=()=>{$('reason20').hidden=!$('reason20').hidden;$('explain20').setAttribute('aria-expanded',String(!$('reason20').hidden));detail()};
 setInterval(detail,600);
 let records,scenario='normal',focus='flow';
 async function ranking(){
  if($('tests').hidden)return;
  try{
   records??=await fetch('eval20.json').then(r=>r.json());
   const rows=records.filter(x=>x.dir===$('period20').value&&x.name===scenario).sort((a,b)=>b.returnPct-a.returnPct);
   const num=v=>v.toLocaleString('tr-TR',{minimumFractionDigits:2,maximumFractionDigits:2});
   const scale=Math.max(1,...rows.map(x=>Math.abs(x.returnPct)));
   $('ranking20').replaceChildren(...rows.map(x=>{
    const b=document.createElement('button'),i=document.createElement('i'),net=document.createElement('b');
    b.setAttribute('aria-pressed',String(focus===x.id));b.textContent=Pilot17.names[x.id];i.style.width=Math.abs(x.returnPct)/scale*100+'%';
    if(x.returnPct>0)i.style.background='#12ab8a';
    net.textContent=(x.returnPct<0?'−':'')+'%'+num(Math.abs(x.returnPct));b.append(i,net);
    b.onclick=()=>{focus=x.id;ranking();document.querySelector('#ranking20 [aria-pressed=true]')?.focus()};return b;
   }));
   const f=rows.find(r=>r.id===focus);
   text('focus20',Pilot17.names[f.id]+' · '+f.closed+' kapanış · '+f.open+' açık · '+num(f.fees)+' ₺ komisyon · En büyük düşüş %'+num(f.ddPct)+' · Son değer '+num(500+f.net)+' ₺');
  }catch{text('focus20','Arşiv verisi okunamadı. Uygulama paketini kontrol edin.')}
 }
 $('period20').onchange=ranking;
 $('scenarios20').onclick=e=>{
  if(!e.target.dataset.case)return;
  scenario=e.target.dataset.case;
  for(const b of $('scenarios20').children)b.setAttribute('aria-pressed',String(b===e.target));ranking()
 };
 window.addEventListener('hashchange',ranking);ranking();
})();
