(()=>{
  const marks={
    BTC:'<circle r="24" fill="#ff991a"/><text transform="rotate(12)" text-anchor="middle" y="11" fill="white" font-size="32" font-weight="bold">₿</text>',
    ETH:'<circle r="24" fill="#647bf2"/><path fill="white" d="M0-18 -11 1 0 7 11 1Z M0 10 -11 4 0 19 11 4Z"/><path fill="#b7caff" d="M0-18V7L11 1ZM0 10V19L11 4Z"/>',
    SOL:'<defs><linearGradient id="w13sol" x2="0" y2="1"><stop stop-color="#32ffc9"/><stop offset="1" stop-color="#aa58ff"/></linearGradient></defs><circle r="24" fill="#181831"/><path fill="url(#w13sol)" d="M-10-11H15L10-6H-15ZM-15-2.5H10L15 2.5H-10ZM-10 6H15L10 11H-15Z"/>',
    XRP:'<circle r="24" fill="#242f45"/><path stroke="white" stroke-width="3.5" d="M-14-11H-12L-5-5Q0 0 5-5L12-11H14M-14 11H-12L-5 5Q0 0 5 5L12 11H14" fill="none"/>',
    BNB:'<circle r="24" fill="#f2b712"/><path fill="white" d="M0-16 9-7 5.5-3.5 0-9-5.5-3.5-9-7ZM0 16 9 7 5.5 3.5 0 9-5.5 3.5-9 7ZM-16 0-12-4-8 0-12 4ZM-4 0 0-4 4 0 0 4ZM8 0 12-4 16 0 12 4Z"/>',
    DOGE:'<circle r="24" fill="#cca33f"/><circle r="20" fill="none" stroke="#f7dc88"/><path fill="none" stroke="white" stroke-width="4.8" d="M-7-12V12H-1Q11 12 11 0T-1-12Z"/><path stroke="white" stroke-width="3" d="M-13 0H3"/>'
  };
  const indices=Object.keys(marks);
  let host,select;
  function create(){
    let ticks='',spokes='';
    for(let i=0;i<96;i++){
      ticks+='<path transform="rotate('+i*3.75+')" d="M0 -105v'+(i%4?4:8)+'"/>';
    }
    indices.forEach((k,i)=>{
      spokes+='<g transform="rotate('+i*60+')"><path d="M0-45V-146" stroke="#b6cbe9"/><circle cy="-81" r="5" fill="white" stroke="#c8d8ec"/><circle cy="-81" r="2.8" class="w13node"/></g>';
    });
    host.innerHTML='<svg class="w13dial" viewBox="0 0 400 400" aria-hidden="true"><g transform="translate(200 184)" fill="none">'+
      '<circle r="167" stroke="#d9e2f0" stroke-dasharray="2 6"/><circle r="146" stroke="#c1cde3" stroke-dasharray="4 5"/>'+
      '<circle r="122" stroke="#a5eadc" stroke-width="3" pathLength="360" stroke-dasharray="36 24" stroke-dashoffset="-12" stroke-linecap="round"/>'+
      '<circle r="114" stroke="#d8e0ef" stroke-dasharray="2 5"/><g stroke="#a6b6d2">'+ticks+'</g>'+
      '<circle r="81" stroke="#bfcdf1" stroke-dasharray="3 6"/>'+spokes+
      '<g class="w13scan"><circle r="122" stroke="#22d9ad" stroke-width="3" pathLength="360" stroke-dasharray="19 341" stroke-linecap="round"/><circle cx="122" r="4.2" fill="#30e5bc"/></g>'+
      '</g></svg><div class="w13bot" aria-hidden="true"><i></i><i></i></div>';
    indices.forEach((k,i)=>{
      const b=document.createElement('button'),a=i*Math.PI/3;
      b.type='button';
      b.style.left=(50+36.5*Math.sin(a))+'%';
      b.style.top=(46-36.5*Math.cos(a))+'%';
      b.innerHTML='<svg viewBox="-24 -24 48 48" aria-hidden="true">'+marks[k]+'</svg><b>'+k+'</b><span></span>';
      b.onclick=()=>select?.(k);
      host.append(b);
    });
  }
  window.drawWheel13=(items,selected,onSelect)=>{
    const root=document.getElementById('wheel13');
    if(!root)return;
    select=onSelect;
    if(host!==root){host=root;create()}
    const buttons=host.querySelectorAll('button'),nodes=host.querySelectorAll('.w13node');
    indices.forEach((k,i)=>{
      const item=items.find(x=>x.k===k),b=buttons[i],amount=item?.amount??'—';
      b.disabled=!item;
      b.classList.toggle('w13off',!item?.on);
      b.setAttribute('aria-pressed',String(k===selected));
      const label=[k,amount,item?.on?item.state:'Devre dışı'].filter(Boolean).join(' · ');
      b.setAttribute('aria-label',label);
      b.title=label;
      if(b.lastChild.textContent!==amount)b.lastChild.textContent=amount;
      nodes[i].setAttribute('fill',!item?.on?'#c5cfdd':item.state==='Açık'?'#13bea0':'#8475fa');
    });
  };
})();
