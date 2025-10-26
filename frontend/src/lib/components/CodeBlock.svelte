<script lang="ts">
  import hljs from 'highlight.js/lib/core';
  import javascript from 'highlight.js/lib/languages/javascript';
  import typescript from 'highlight.js/lib/languages/typescript';
  import rust from 'highlight.js/lib/languages/rust';
  import python from 'highlight.js/lib/languages/python';
  import bash from 'highlight.js/lib/languages/bash';

  // Register languages once
  hljs.registerLanguage('javascript', javascript);
  hljs.registerLanguage('typescript', typescript);
  hljs.registerLanguage('rust', rust);
  hljs.registerLanguage('python', python);
  hljs.registerLanguage('bash', bash);

  export let code: string;
  export let language: string = 'typescript';

  let copied = false;
  
  // Use hljs.highlight() to get highlighted HTML
  $effect(() => {
    // Re-run when code or language changes
    code;
    language;
  });
  
  function getHighlightedCode(): string {
    try {
      return hljs.highlight(code, { language }).value;
    } catch {
      // Fallback to plain text if language not supported
      return code;
    }
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(code);
      copied = true;
      setTimeout(() => (copied = false), 1200);
    } catch {}
  }
</script>

<div class="relative group">
  <button
    class="absolute right-2 top-2 opacity-0 group-hover:opacity-100 focus:opacity-100 rounded-md border border-slate-700 bg-slate-800/80 px-3 py-1 text-[11px] font-medium text-slate-100 hover:bg-slate-700/80 transition"
    on:click={copy}
    aria-label="Copy code"
  >
    {#if copied}
      Copied
    {:else}
      Copy
    {/if}
  </button>

  <pre class="overflow-x-auto rounded-lg border border-slate-800 bg-slate-900/60 p-4">
    <code class="hljs language-{language}">
      {@html getHighlightedCode()}
    </code>
  </pre>
</div>
