<script lang="ts">
  type SearchResult = {
    path: string;
    name: string;
    size: number;
    is_dir: boolean;
    extension: string;
  };

  type Props = {
    results: SearchResult[];
    query: string;
  };

  let { results, query }: Props = $props();

  // ファイルサイズを人間が読みやすい形式に変換
  function formatSize(bytes: number): string {
    if (bytes === 0) return '-';
    if (bytes < 2**10 ) return `${bytes} B`;
    if (bytes < (2**10)**2) return `${(bytes / (2**10)).toFixed(1)} KB`;
    if (bytes < (2**10)**3) return `${(bytes / ((2**10)**2)).toFixed(1)} MB`;
    return `${(bytes / ((2**10)**3) ).toFixed(1)} GB`;
  }

  // 拡張子ごとのアイコン
  function getIcon(result: SearchResult): string {
    if (result.is_dir) return '📁';
    const ext = result.extension.toLowerCase();
    if (['jpg', 'jpeg', 'png', 'gif', 'webp', 'svg'].includes(ext)) return '🖼️';
    if (['mp4', 'mov', 'avi', 'mkv'].includes(ext)) return '🎬';
    if (['mp3', 'wav', 'flac', 'aac'].includes(ext)) return '🎵';
    if (['pdf'].includes(ext)) return '📄';
    if (['zip', 'tar', 'gz', 'rar', '7z'].includes(ext)) return '🗜️';
    if (['md', 'txt'].includes(ext)) return '📝';
    if (['js', 'ts', 'svelte', 'rs', 'py', 'go', 'java', 'c', 'cpp'].includes(ext)) return '💻';
    if (['json', 'yaml', 'yml', 'toml'].includes(ext)) return '⚙️';
    return '📃';
  }

  // クエリにマッチした部分をハイライト
  function highlight(name: string, q: string): string {
    if (!q) return name;
    const regex = new RegExp(`(${q.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')})`, 'gi');
    return name.replace(regex, '<mark>$1</mark>');
  }

  // パスからディレクトリ部分だけ取得
  function dirPart(path: string, name: string): string {
    return path.slice(0, path.length - name.length - 1);
  }
</script>

<div class="result-list">
  {#if results.length === 0}
    <p class="empty">結果がありません</p>
  {:else}
    <div class="count">{results.length} 件見つかりました</div>
    {#each results as result (result.path)}
      <div class="result-item" class:is-dir={result.is_dir}>
        <span class="icon">{getIcon(result)}</span>
        <div class="info">
          <span class="name">
            {@html highlight(result.name, query)}
          </span>
          <span class="path">{dirPart(result.path, result.name)}</span>
        </div>
        <span class="size">{result.is_dir ? '' : formatSize(result.size)}</span>
      </div>
    {/each}
  {/if}
</div>

<style>
  .result-list {
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }

  .count {
    font-size: 0.8rem;
    color: #888;
    margin-bottom: 0.3rem;
  }

  .empty {
    text-align: center;
    color: #555;
    padding: 2rem;
  }

  .result-item {
    display: flex;
    align-items: center;
    gap: 0.7rem;
    padding: 0.6rem 0.8rem;
    background: #1a1a2e;
    border: 1px solid #2a2a4a;
    border-radius: 7px;
    transition: background 0.15s;
  }

  .result-item:hover {
    background: #222240;
  }

  .result-item.is-dir {
    border-color: #3a3a6a;
  }

  .icon {
    font-size: 1.2rem;
    flex-shrink: 0;
  }

  .info {
    flex: 1;
    overflow: hidden;
    display: flex;
    flex-direction: column;
    gap: 0.15rem;
  }

  .name {
    font-size: 0.9rem;
    color: #eee;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .name :global(mark) {
    background: #6c63ff55;
    color: #a89fff;
    border-radius: 2px;
    padding: 0 1px;
  }

  .path {
    font-size: 0.72rem;
    color: #666;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .size {
    font-size: 0.75rem;
    color: #666;
    white-space: nowrap;
    flex-shrink: 0;
  }
</style>