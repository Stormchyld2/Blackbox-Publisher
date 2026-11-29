<script lang="ts">
  import fixture from '../prototype/book.json';
  import title from '../prototype/manuscript/title.md?raw';
  import chapter from '../prototype/manuscript/chapter.md?raw';
  import reference from '../prototype/manuscript/reference.md?raw';
  import css from '../prototype/book.css?raw';

  import { invoke } from '@tauri-apps/api/core';
  type Book = {schemaVersion:number;id:string;title:string;css:string;sections:{path:string;type:string}[]};
  type Loaded = {book:Book; drafts:string[]; stylesheet:string; root:string};
  let book = $state<Book>(fixture);
  let originals = $state([title, chapter, reference]);
  let originalCss = $state(css);
  let root = $state('');
  let busy = $state(false);
  let message = $state('');
  let drafts = $state([...originals]);
  let stylesheet = $state(css);
  let selected = $state(0);
  let tab = $state<'Markdown' | 'CSS'>('Markdown');
  let sidebar = $state(true);
  let preview = $state(true);
  let pdfUrl = $state('');
  let dirty = $derived(drafts.some((text, i) => text !== originals[i]) || stylesheet !== originalCss);

  let creating = $state(false);
  let newTitle = $state('');
  let newAuthor = $state('');
  let newTemplate = $state('blackbox');
  let pageSize = $state('letter');

  function adopt(result: Loaded) {
    book = result.book; originals = [...result.drafts]; drafts = [...result.drafts];
    originalCss = result.stylesheet; stylesheet = result.stylesheet;
    root = result.root; selected = 0; tab = 'Markdown';
    if (pdfUrl) URL.revokeObjectURL(pdfUrl);
    pdfUrl = '';
  }

  async function createBook() {
    if (busy || !newTitle.trim() || (dirty && !confirm('Discard unsaved changes?'))) return;
    busy = true; message = '';
    try {
      const result = await invoke<Loaded | null>('create_book', {title:newTitle, author:newAuthor, template:newTemplate, pageSize});
      if (!result) return;
      adopt(result); creating = false; newTitle = ''; newAuthor = ''; message = 'Book created.';
    } catch (error) { message = String(error); } finally { busy = false; }
  }

  async function openBook() {
    if (busy || (dirty && !confirm('Discard unsaved changes and open another book?'))) return;
    busy = true; message = '';
    try {
      const result = await invoke<Loaded | null>('open_book');
      if (!result) return;
      adopt(result);
    } catch (error) { message = String(error); } finally { busy = false; }
  }

  async function saveCurrent() {
    if (!root || busy) return;
    busy = true; message = '';
    const index = selected;
    const isCss = tab === 'CSS';
    const content = isCss ? stylesheet : drafts[index];
    try {
      await invoke('save_source', { root, path: isCss ? book.css : book.sections[index].path,
        expected: isCss ? originalCss : originals[index], content });
      if (isCss) originalCss = content; else originals[index] = content;
      message = 'Saved to disk.';
    } catch (error) { message = String(error); } finally { busy = false; }
  }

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
  <div class="brand"><img class="brand-logo" src="/images/blackbox-publisher-logo.png" alt="BlackBox Publisher"></div>
  <div class="toolbar">
    <button aria-pressed={sidebar} onclick={() => sidebar = !sidebar}>Library</button>
    <button aria-pressed={preview} onclick={() => preview = !preview}>Preview</button>
    <button disabled={busy} onclick={() => creating = true}>New book</button>
    <button disabled={busy} onclick={openBook}>Open book</button>
    <button disabled={!root || busy} onclick={saveCurrent}>Save file</button>
    <button onclick={downloadDraft}>Download draft</button>
    <button disabled title="Desktop publishing integration is not connected yet">Export PDF</button>
  </div>
</header>
{#if creating}
  <section class="new-book" aria-label="Create book">
    <form onsubmit={(event) => { event.preventDefault(); void createBook(); }}>
      <h2>New book</h2>
      <label>Book title<input required maxlength="160" bind:value={newTitle} disabled={busy}></label>
      <label>Author<input bind:value={newAuthor} disabled={busy}></label>
      <label>Template<select bind:value={newTemplate} disabled={busy}><option value="blackbox">BlackBox Protocol (starter)</option><option value="blank">Blank</option></select></label>
      <label>Page size<select bind:value={pageSize} disabled={busy}><option value="letter">US Letter</option><option value="a4">A4</option></select></label>
      <p>Choose a parent folder. A new book folder will be created inside it.</p>
      <div class="toolbar"><button type="submit" disabled={busy || !newTitle.trim()}>Choose folder &amp; create</button><button type="button" disabled={busy} onclick={() => creating = false}>Cancel</button></div>
      <p role="status">{message}</p>
    </form>
  </section>
{/if}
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
      <p class="muted">{root || "Bundled sample · open a book folder"}</p>
    </aside>
  {/if}
  <main class="editor">
    <div class="panel-header"><div><small>WORKSPACE</small><h1>{tab === 'CSS' ? 'Book stylesheet' : book.sections[selected].path.split('/').at(-1)}</h1></div><span class="status">{dirty ? 'Unsaved draft' : 'No unsaved changes'}</span></div>
    <nav class="tabs" aria-label="Editor mode">
      {#each ['Markdown', 'CSS'] as mode}
        <button class:active={tab === mode} onclick={() => tab = mode as 'Markdown' | 'CSS'}>{mode}</button>
      {/each}
    </nav>
    {#if tab === 'Markdown'}
      <textarea aria-label="Markdown source" disabled={busy} spellcheck="false" bind:value={drafts[selected]}></textarea>
    {:else}
      <textarea aria-label="Book CSS" disabled={busy} spellcheck="false" bind:value={stylesheet}></textarea>
    {/if}
    <footer>{tab === 'Markdown' ? drafts[selected].length : stylesheet.length} characters · {root ? "Save file to persist edits." : "Sample drafts are in memory."} {message}</footer>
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
