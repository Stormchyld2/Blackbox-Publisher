<script lang="ts">
  import book from '../prototype/book.json';
  import title from '../prototype/manuscript/title.md?raw';
  import chapter from '../prototype/manuscript/chapter.md?raw';
  import reference from '../prototype/manuscript/reference.md?raw';
  import css from '../prototype/book.css?raw';

  const originals = [title, chapter, reference];
  let drafts = $state([...originals]);
  let stylesheet = $state(css);
  let selected = $state(0);
  let tab = $state<'Markdown' | 'CSS'>('Markdown');
  let sidebar = $state(true);
  let preview = $state(true);
  let pdfUrl = $state('');
  let dirty = $derived(drafts.some((text, i) => text !== originals[i]) || stylesheet !== css);

  function openPdf(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    if (!file) return;
    if (pdfUrl) URL.revokeObjectURL(pdfUrl);
    pdfUrl = URL.createObjectURL(file);
  }

  function downloadDraft() {
    const text = tab === 'CSS' ? stylesheet : drafts[selected];
    const name = tab === 'CSS' ? 'book.css' : book.sections[selected].path.split('/').at(-1)!;
    const url = URL.createObjectURL(new Blob([text], { type: 'text/plain;charset=utf-8' }));
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    link.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
  }
</script>

<header class="topbar">
  <div class="brand"><span class="mark" aria-hidden="true">◆</span><div>BLACKBOX <strong>PUBLISHER</strong><small>PUBLICATION WORKSPACE</small></div></div>
  <div class="toolbar">
    <button aria-pressed={sidebar} onclick={() => sidebar = !sidebar}>Library</button>
    <button aria-pressed={preview} onclick={() => preview = !preview}>Preview</button>
    <button onclick={downloadDraft}>Download draft</button>
    <button disabled title="Desktop publishing integration is not connected yet">Export PDF</button>
  </div>
</header>
<div class="workspace">
  {#if sidebar}
    <aside class="library">
      <div class="section-label">BOOK LIBRARY</div>
      <label for="book">Current book</label>
      <select id="book"><option>{book.title}</option></select>
      <div class="section-label">MANUSCRIPT</div>
      {#each book.sections as section, i}
        <button class:active={selected === i && tab === 'Markdown'} class="tree" onclick={() => { selected = i; tab = 'Markdown'; }}>
          <span class="file-icon">▤</span>{section.path.split('/').at(-1)}
        </button>
      {/each}
      <div class="section-label">PRESENTATION</div>
      <button class="tree" class:active={tab === 'CSS'} onclick={() => tab = 'CSS'}>◈ Book stylesheet</button>
      <p class="muted">Prototype library · bundled sample only</p>
    </aside>
  {/if}
  <main class="editor">
    <div class="panel-header"><div><small>WORKSPACE</small><h1>{tab === 'CSS' ? 'Book stylesheet' : book.sections[selected].path.split('/').at(-1)}</h1></div><span class="status">{dirty ? 'Unsaved draft' : 'Original fixture'}</span></div>
    <nav class="tabs" aria-label="Editor mode">
      {#each ['Markdown', 'CSS'] as mode}
        <button class:active={tab === mode} onclick={() => tab = mode as 'Markdown' | 'CSS'}>{mode}</button>
      {/each}
    </nav>
    {#if tab === 'Markdown'}
      <textarea aria-label="Markdown source" spellcheck="false" bind:value={drafts[selected]}></textarea>
    {:else}
      <textarea aria-label="Book CSS" spellcheck="false" bind:value={stylesheet}></textarea>
    {/if}
    <footer>{tab === 'Markdown' ? drafts[selected].length : stylesheet.length} characters · Drafts are in memory; download before closing.</footer>
  </main>
  {#if preview}
    <aside class="preview">
      <div class="panel-header"><div><small>PUBLICATION</small><h2>PDF preview</h2></div><label class="file-button">Open PDF<input type="file" accept="application/pdf" onchange={openPdf}></label></div>
      {#if pdfUrl}
        <iframe title="Selected publication PDF" src={pdfUrl}></iframe>
      {:else}
        <div class="preview-empty"><div class="paper"><span>BLACKBOX</span><strong>PUBLICATION<br>PREVIEW</strong><hr><p>Open a generated PDF to inspect its pages.</p></div><p>Live rendering is not connected in this UI block.</p></div>
      {/if}
    </aside>
  {/if}
</div>
