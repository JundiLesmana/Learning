use axum::response::Html;
use crate::pages::layout::layout;

pub async fn handler() -> Html<String> {
    let body = r#"<div class="mst-page"><h1>Studi Kasus: Minimum Spanning Tree</h1><p>Modul A: pewarnaan graf mengikuti langkah.</p><svg id="g" width="320" height="220"></svg><div id="out"></div><script>
const edges=[{u:'A',v:'B',w:4,index:0},{u:'A',v:'C',w:3,index:1},{u:'B',v:'C',w:1,index:2},{u:'B',v:'D',w:2,index:3},{u:'C',v:'D',w:4,index:4},{u:'C',v:'E',w:5,index:5},{u:'D',v:'E',w:7,index:6}];
const nodes=['A','B','C','D','E'];
const pos={A:[60,40],B:[160,40],C:[110,120],D:[210,120],E:[160,200]};
function kruskal(edges,nodes){const sorted=edges.slice().sort((a,b)=>a.w-b.w||(a.index-b.index));const parent={};const rank={};nodes.forEach(n=>{parent[n]=n;rank[n]=0;});function find(x){if(parent[x]!==x)parent[x]=find(parent[x]);return parent[x];}const mst=[];const events=[];const target=nodes.length-1;for(const e of sorted){if(mst.length>=target){events.push({type:'skip',edge:e});continue;}const ru=find(e.u),rv=find(e.v);if(ru===rv){events.push({type:'reject',edge:e});}else{if(rank[ru]<rank[rv])parent[ru]=rv;else if(rank[ru]>rank[rv])parent[rv]=ru;else{parent[rv]=ru;rank[ru]+=1;}mst.push(e);events.push({type:'accept',edge:e});}}return{mst,events};}
const {events}=kruskal(edges,nodes);
const svg=document.getElementById('g');
function color(e,i){let s='gray';for(let k=0;k<=i;k++){const ev=events[k];if(ev.edge.index===e.index){s=ev.type==='accept'?'blue':ev.type==='reject'?'red':'gray';}}return s;}
let i=0;
function render(){svg.innerHTML='';edges.forEach(e=>{const [x1,y1]=pos[e.u],[x2,y2]=pos[e.v];const l=document.createElementNS('http://www.w3.org/2000/svg','line');l.setAttribute('x1',x1);l.setAttribute('y1',y1);l.setAttribute('x2',x2);l.setAttribute('y2',y2);const c=color(e,i);l.setAttribute('stroke',c);l.setAttribute('stroke-width',c==='blue'?3:1.5);if(c==='red')l.setAttribute('stroke-dasharray','4');svg.appendChild(l);});nodes.forEach(n=>{const [x,y]=pos[n];const c=document.createElementNS('http://www.w3.org/2000/svg','circle');c.setAttribute('cx',x);c.setAttribute('cy',y);c.setAttribute('r',12);c.setAttribute('fill','#fff');c.setAttribute('stroke','#333');svg.appendChild(c);const t=document.createElementNS('http://www.w3.org/2000/svg','text');t.setAttribute('x',x);t.setAttribute('y',y+4);t.setAttribute('text-anchor','middle');t.textContent=n;svg.appendChild(t);});}
render();
const out=document.getElementById('out');
const prev=document.createElement('button');prev.textContent='Mundur';prev.onclick=()=>{if(i>0)i--;render();out.textContent='Langkah '+(i+1)+'/'+events.length;};
const next=document.createElement('button');next.textContent='Maju';next.onclick=()=>{if(i<events.length-1)i++;render();out.textContent='Langkah '+(i+1)+'/'+events.length;};
out.before(prev,next);
</script></div>"#;
    Html(layout("Studi Kasus: Minimum Spanning Tree", "mst", "/Learning/", body))
}