<script lang="ts">
	import '../app.css';
	import favicon from '$lib/assets/favicon.svg';
  import 'highlight.js/styles/github-dark.css';

	let { children } = $props();
</script>

<svelte:head>
	<link rel="icon" href={favicon} />
</svelte:head>

<main class="min-h-screen bg-gradient-to-b from-slate-950 to-slate-900 text-slate-100">
  <div class="mx-auto max-w-5xl px-4 py-8">
    {@render children?.()}
  </div>
  </main>
