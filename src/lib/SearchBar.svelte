<script lang="ts">
    type Props = {
        root: string;
        query: string;
        includeHidden: boolean;
        isSearching: boolean;
        onSelectRoot: () => void;
        onSearch: () => void;
        onQueryChange: (q: string) => void;
        onIncludeHiddenChange: (v: boolean) => void;
    };

    let {
        root,
        query,
        includeHidden,
        isSearching,
        onSelectRoot,
        onSearch,
        onQueryChange,
        onIncludeHiddenChange,
    }: Props = $props();

    function handleKeydown(e: KeyboardEvent) {
        if (e.key === 'Enter') onSearch();
    }
</script>

<div class="searchbar">
    <!-- ファイル選択 -->
    <div class="row">
        <button class="folder-btn" onclick={onSelectRoot}>
            📁 フォルダ選択
        </button>
        <span class="root-path">{root || '未選択'}</span>
    </div>

    <!-- 検索入力 -->
    <div class="row">
        <input
            type="text"
            value={query}
            placeholder="ファイル名を入力"
            oninput={(e) => onQueryChange((e.target as HTMLInputElement).value)}
            onkeydown={handleKeydown}
            disabled={!root}
        />
        <button
            class="search-btn"
            onclick={onSearch}
            disabled={!root || isSearching}
        >
            {isSearching ? '検索中...' : '🔍 検索'}
        </button>
    </div>

    <!-- オプション -->
    <div class="row options">
        <label>
            <input
                type="checkbox"
                checked={includeHidden}
                onchange={(e) => onIncludeHiddenChange((e.target as HTMLInputElement).checked)}
            />
            隠しファイルを含める
        </label>
    </div>
</div>

<style>
    .searchbar {
        background: #1a1a2e;
        border: 1px solid #2a2a4a;
        border-radius: 10px;
        padding: 1rem;
        display: flex;
        flex-direction: column;
        gap: 0.7rem;
    }

    .row {
        display: flex;
        align-items: center;
        gap: 0.6rem;
    }

    .folder-btn {
        padding: 0.5rem 1rem;
        background: #2a2a4a;
        color: #eee;
        border: 1px solid #3a3a6a;
        border-radius: 6px;
        cursor: pointer;
        font-size: 0.85rem;
        white-space: nowrap;
        transition: background 0.15s;
    }

    .folder-btn:hover {
        background: #3a3a6a;
    }

    .root-path {
        font-size: 0.8rem;
        color: #888;
        overflow: hidden;
        text-overflow: ellipsis;
        white-space: nowrap;
    }

    input[type="text"] {
        flex: 1;
        padding: 0.6rem 0.8rem;
        background: #0f0f1a;
        border: 1px solid #3a3a5a;
        border-radius: 6px;
        color: #eee;
        font-size: 0.9rem;
        outline: none;
        transition: border-color 0.15s;
    }

    input[type="text"]:focus {
        border-color: #6c63ff;
    }

    input[type="text"]:disabled {
        opacity: 0.4;
        cursor: not-allowed;
    }

    .search-btn {
        padding: 0.6rem 1.4rem;
        background: #6c63ff;
        color: white;
        border: none;
        border-radius: 6px;
        cursor: pointer;
        font-weight: bold;
        font-size: 0.9rem;
        white-space: nowrap;
        transition: background 0.15s;
    }

    .search-btn:hover:not(:disabled) {
        background: #574fd6;
    }

    .search-btn:disabled {
        opacity: 0.4;
        cursor: not-allowed;
    }

    .options {
        font-size: 0.82rem;
        color: not-allowed;
    }

    label {
        display: flex;
        align-items: center;
        gap: 0.4rem;
        cursor: pointer;
    }
</style>