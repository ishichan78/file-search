<script lang="ts">
  import { invoke } from '@tauri-apps/api/core';
  import { listen } from '@tauri-apps/api/event';
  import { open } from '@tauri-apps/plugin-dialog';
  import { onMount, onDestroy } from 'svelte';
  import SearchBar from '$lib/SearchBar.svelte';
  import ResultList from '$lib/ResultList.svelte';

  // --- 型定義 ---
  interface SearchResult {
    path: string;
    name: string;
    size: number;
    is_dir: boolean;
    extension: string;
  }

  interface SearchProgress {
    current_dir: string;
    found_count: number;
    is_done: boolean;
  }

  // --- 状態 ---
  let root = $state('');
  let query = $state('');
  let includeHidden = $state(false);
  let isSearching = $state(false);
  let results = $state<SearchResult[]>([]);
  let progress = $state<SearchProgress | null>(null);
  let hasSearched = $state(false);

  // --- イベントリスナーの解除用 ---
  let unlisten: (() => void) | null = null;

  // --- フォルダ選択 ---
  async function handleSelectRoot() {
    const selected = await open({ directory: true, multiple: false });
    if (typeof selected === 'string') {
      root = selected;
      results = [];
      hasSearched = false;
    }
  }

  // --- 検索実行 ---
  async function handleSearch() {
    if (!root || isSearching) return;

    isSearching = true;
    hasSearched = true;
    results = [];
    progress = null;

    // 進捗イベントを購読
    unlisten = await listen<SearchProgress>('search-progress', (event) => {
      progress = event.payload;
    });

    try {
      results = await invoke<SearchResult[]>('search_files', {
        root,
        query,
        includeHidden,
      });
    } catch (e) {
      console.error(e);
    } finally {
      isSearching = false;
      if (unlisten) {
        unlisten();
        unlisten = null;
      }
    }
  }

  onDestroy(() => {
    if (unlisten) unlisten();
  });
</script>

<svelte:head>
  <title>ファイル検索</title>
</svelte:head>

<main>
  <div class="container">
    <h1>🔍 ファイル検索</h1>

    <SearchBar
      {root}
      {query}
      {includeHidden}
      {isSearching}
      onSelectRoot={handleSelectRoot}
      onSearch={handleSearch}
      onQueryChange={(q) => (query = q)}
      onIncludeHiddenChange={(v) => (includeHidden = v)}
    />

    <!-- 進捗表示 -->
    {#if isSearching && progress}
      <div class="progress">
        <div class="progress-spinner"></div>
        <div class="progress-info">
          <span class="progress-count">{progress.found_count} 件見つかり中...</span>
          <span class="progress-dir">{progress.current_dir}</span>
        </div>
      </div>
    {/if}

    <!-- 検索結果 -->
    {#if hasSearched && !isSearching}
      <ResultList {results} {query} />
    {:else if !hasSearched}
      <p class="hint">フォルダを選択してキーワードを入力し、検索ボタンを押してください</p>
    {/if}
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    background: #0f0f1a;
    color: #eee;
    font-family: 'Helvetica Neue', Arial, sans-serif;
  }

  main {
    min-height: 100vh;
    padding: 2rem 1rem;
  }

  .container {
    max-width: 760px;
    margin: 0 auto;
    display: flex;
    flex-direction: column;
    gap: 1.2rem;
  }

  h1 {
    margin: 0;
    font-size: 1.5rem;
    color: #fff;
  }

  .progress {
    display: flex;
    align-items: center;
    gap: 0.8rem;
    padding: 0.8rem 1rem;
    background: #1a1a2e;
    border: 1px solid #2a2a4a;
    border-radius: 8px;
  }

  .progress-spinner {
    width: 18px;
    height: 18px;
    border: 2px solid #3a3a6a;
    border-top-color: #6c63ff;
    border-radius: 50%;
    animation: spin 0.8s linear infinite;
    flex-shrink: 0;
  }

  @keyframes spin {
    to { transform: rotate(360deg); }
  }

  .progress-info {
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
    overflow: hidden;
  }

  .progress-count {
    font-size: 0.85rem;
    color: #aaa;
  }

  .progress-dir {
    font-size: 0.72rem;
    color: #555;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .hint {
    text-align: center;
    color: #555;
    font-size: 0.9rem;
    padding: 2rem;
  }
</style>