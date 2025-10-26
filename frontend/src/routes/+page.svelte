<script lang="ts">
  import CodeBlock from '$lib/components/CodeBlock.svelte';

  const code = `// Share code snippets from your terminal in seconds
type Snippet = {
  id: string;
  title?: string;
  language: string;
  code: string;
};

export function createSnippet(input: Omit<Snippet, 'id'>): Promise<Snippet> {
  return new Promise((resolve) => {
    const id = Math.random().toString(36).slice(2, 8);
    resolve({ id, ...input });
  });
}

// Example
await createSnippet({
  title: 'Hello world',
  language: 'typescript',
  code: "console.log('SnipKit 🚀')"
});`;

  const language = 'typescript';
</script>

<section class="mx-auto max-w-3xl px-4 py-12">
  <div class="mb-6">
    <h1 class="text-3xl font-bold tracking-tight">SnipKit</h1>
    <p class="mt-2 text-sm text-slate-400">Fast, pretty, copyable snippets — powered by SvelteKit + Tailwind + highlight.js</p>
  </div>

  <CodeBlock {code} language={language} />
</section>
