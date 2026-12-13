// Relatório local e autônomo. O navegador lê apenas as imagens escolhidas
// pelo usuário. Os dados vêm da mesma execução, sem buscar arquivos antigos.
import { writeFileSync } from 'node:fs';
import { join } from 'node:path';

export function writePixelReport(dir, summary, rows) {
  const data = JSON.stringify(rows).replaceAll('<', '\\u003c');
  const format = n => n.toLocaleString('pt-BR');
  writeFileSync(join(dir, 'index.html'), `<!doctype html>
<html lang="pt-BR"><meta charset="utf-8"><meta name="viewport" content="width=device-width">
<title>Coss e GPUI · Comparação visual</title>
<style>
*{box-sizing:border-box}body{font:15px/1.45 system-ui;margin:0;color:#202327;background:#f7f8fa}
main{max-width:1440px;margin:auto;padding:clamp(14px,3vw,42px)}h1,h2,p{margin:0 0 10px}
h1{font-size:26px;letter-spacing:-.7px}h2{font-size:19px}p,small{color:#505866}
.layout{display:grid;grid-template-columns:minmax(240px,28%) minmax(0,1fr);gap:20px;margin-top:24px}
aside,article{border-radius:12px;border:1px solid #d6dce3;background:white;padding:16px;min-width:0}
input,select,button{background:white;color:inherit;font:inherit;border:1px solid #d6dce3;padding:9px;border-radius:6px;width:100%;margin:0 0 8px}
button{text-align:left;cursor:pointer;margin:0;border:none;overflow-wrap:anywhere}button:hover{background:#f1f4f9}
button[aria-current=true]{background:#e4edfc;color:#123d80}button small{display:block;font-variant-numeric:tabular-nums}
#list{max-height:65vh;overflow:auto;margin-top:10px}.grid{display:grid;grid-template-columns:1fr 1fr;gap:12px}
figure{min-width:0;margin:0}figcaption{margin:8px 0;font-weight:600}.panel{overflow:hidden;background:black}
img{display:block;image-rendering:pixelated;max-width:none}a{color:#1454a6}
@media(max-width:780px){.layout{display:block}#list{height:180px}article{margin-top:12px}.grid{grid-template-columns:1fr}}
</style>
<main><h1>Coss Web e GPUI · ${summary.exact ? 'Comparação exata' : 'Verificação visual'}</h1>
<p>${summary.complete ? '' : 'Rodada incompleta. '}${format(summary.states)} recortes neste lote · ${format(summary.different)} com diferenças · ${format(summary.changed)} pixels divergentes na área comum</p>
<p>Escala de 200%. A comparação inclui o componente, os halos e os popups selecionados.
Uma diferença de rasterização também entra na contagem. O fundo externo é mascarado.</p>
<div class="layout"><aside><input type="search" id="q" aria-label="Buscar" placeholder="Buscar componente ou estado">
<select id="filter" aria-label="Filtrar"><option value="all">Todos os recortes</option><option value="diff">Com diferenças</option>
<option value="same">Idênticos</option><option value="size">Tamanho diferente</option><option value="image">Com imagem de diagnóstico</option></select>
<small id="count"></small><div id="list"></div></aside>
<article><h2 id="title"></h2><p id="numbers"></p><p id="dimensions"></p><p id="first"></p>
<a id="open" target="_blank" rel="noopener">Abrir imagem em tamanho real</a><div class="grid" id="panels"></div></article>
</div></main>
<script>
const rows=${data}, el=id=>document.getElementById(id), fmt=n=>n.toLocaleString('pt-BR');
const label=r=>[r.page, r.theme==='dark'?'escuro':'claro',r.region,r.state].join(' · ');
const stats=r=>r.identical?'Idêntico':fmt(r.changed)+' pixels diferentes'+(r.sizeMismatch?' · tamanho diferente':'');
function show(r,button){
  const last=el('list').querySelector('[aria-current=true]');
  if(last)last.removeAttribute('aria-current');
  if(button)button.setAttribute('aria-current','true');
  el('title').textContent=r?label(r):'Nenhum recorte encontrado';
  el('numbers').textContent=r?stats(r)+' · diferença máxima por canal de '+r.maxDelta:'';
  el('dimensions').textContent=r?'Dimensões de referência em repouso, em pixels lógicos · Web '+r.web.join(' × ')+' · GPUI '+r.gpui.join(' × '):'';
  const f=r?.first;
  el('first').textContent=f?'Primeiro pixel diferente em ('+f.x+', '+f.y+') · Web RGBA ('+f.web.join(', ')+') · GPUI RGBA ('+f.gpui.join(', ')+')':'';
  el('panels').replaceChildren();
  el('open').hidden=!r?.diagnostic;
  if(!r?.diagnostic)return;
  const url='./'+encodeURIComponent(r.page+'-'+r.theme)+'/'+encodeURIComponent(r.diagnostic);
  el('open').href=url;
  ['Coss Web','GPUI','Diferença absoluta','Diferença ampliada'].forEach((name,i)=>{
    const figure=document.createElement('figure'), caption=document.createElement('figcaption');
    const box=document.createElement('div'),img=new Image();
    caption.textContent=name; box.className='panel';img.alt=name;img.src=url;
    img.style.width=(400+2400/r.width)+'%';
    img.style.marginLeft=(-100*i*(r.width+8)/r.width)+'%';
    box.append(img);figure.append(caption,box);el('panels').append(figure);
  });
}
function refresh(){
  const text=el('q').value.toLowerCase(),key=el('filter').value;
  const matches=rows.filter(r=>label(r).toLowerCase().includes(text)&&
    ({all:true,diff:!r.identical,same:r.identical,size:r.sizeMismatch,image:r.diagnostic})[key]);
  el('count').textContent=matches.length+' recortes';
  const list=el('list');list.replaceChildren();
  for(const r of matches){
    const button=document.createElement('button'),small=document.createElement('small');
    button.textContent=label(r);small.textContent=stats(r);button.append(small);
    button.onclick=()=>show(r,button);list.append(button);
  }
  list.scrollTop=0;show(matches[0],list.firstElementChild);
}
rows.sort((a,b)=>Number(!!b.diagnostic)-Number(!!a.diagnostic)||b.changed-a.changed);
el('q').oninput=el('filter').onchange=refresh;refresh();
</script></html>`);
}
