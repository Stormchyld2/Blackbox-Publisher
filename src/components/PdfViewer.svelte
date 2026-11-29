<script lang="ts">
 import {getDocument,GlobalWorkerOptions,type PDFDocumentProxy,type RenderTask} from 'pdfjs-dist';
 import worker from 'pdfjs-dist/build/pdf.worker.min.mjs?url';
 GlobalWorkerOptions.workerSrc=worker;
 let {url}:{url:string}=$props();
 let doc=$state.raw<PDFDocumentProxy|null>(null);
 let page=$state(1),zoom=$state(100),spread=$state(false),fit=$state(true),width=$state(600),error=$state(''),loading=$state(false);
 let first:HTMLCanvasElement,second:HTMLCanvasElement;
 $effect(()=>{
   const source=url;let active=true;doc=null;page=1;error='';loading=true;
   const task=getDocument({url:source,isEvalSupported:false});
   task.promise.then(d=>{if(active){doc=d;loading=false;}}).catch(e=>{if(active){error=String(e);loading=false;}});
   return ()=>{active=false;void task.destroy().catch(()=>{});};
 });
 $effect(()=>{
   const d=doc,n=page,z=zoom,w=width,f=fit,s=spread,a=first,b=second;
   if(!d||!a)return;
   let active=true;const tasks:RenderTask[]=[];
   async function draw(canvas:HTMLCanvasElement,index:number){
     if(!d||index>d.numPages)return;
     const p=await d.getPage(index);if(!active)return;
     const base=p.getViewport({scale:1});
     const scale=f?Math.max(.1,(w-32)/(s?2:1)/base.width):z/100;
     const vp=p.getViewport({scale});canvas.width=Math.ceil(vp.width);canvas.height=Math.ceil(vp.height);
     const context=canvas.getContext('2d');if(!context)return;
     const task=p.render({canvas,canvasContext:context,viewport:vp});tasks.push(task);await task.promise;
   }
   void Promise.all([draw(a,n),...(s&&b?[draw(b,n+1)]:[])]).catch(e=>{if(active)error=String(e);});
   return ()=>{active=false;tasks.forEach(t=>t.cancel());};
 });
</script>
<div class="pdf-tools">
 <button disabled={!doc||page<=1} onclick={()=>page=Math.max(1,page-(spread?2:1))}>Previous</button>
 <input aria-label="Page number" type="number" min="1" max={doc?.numPages||1} value={page} onchange={e=>page=Math.max(1,Math.min(doc?.numPages||1,Number(e.currentTarget.value)||1))}/>
 <span>/ {doc?.numPages||0}</span>
 <button disabled={!doc||page>=doc.numPages} onclick={()=>page=Math.min(doc?.numPages||1,page+(spread?2:1))}>Next</button>
 <button onclick={()=>{fit=false;zoom=Math.max(25,zoom-25);}}>−</button><span>{fit?'Fit':zoom+'%'}</span><button onclick={()=>{fit=false;zoom=Math.min(250,zoom+25);}}>+</button>
 <button aria-pressed={fit} onclick={()=>fit=!fit}>Fit width</button><button aria-pressed={spread} onclick={()=>spread=!spread}>Spread</button>
</div>
<div class="pdf-canvas-area" bind:clientWidth={width}>
 {#if loading}<p>Loading PDF…</p>{/if}{#if error}<p role="alert">{error}</p>{/if}
 {#if doc}<div class="pdf-pages"><canvas bind:this={first} aria-label={'Page '+page}></canvas>{#if spread&&page<doc.numPages}<canvas bind:this={second} aria-label={'Page '+(page+1)}></canvas>{/if}</div>{/if}
</div>
