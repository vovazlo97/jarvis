<script lang="ts">
    import { createEventDispatcher } from "svelte"

    export let plugin: {
        id: string
        name: string
        description: string
        version: string
        author: string
        tags: string[]
        trust_level: string
        homepage: string | null
    }
    export let installed: boolean = false
    export let installing: boolean = false

    const dispatch = createEventDispatcher()
</script>

<div class="card">
    <div class="card-header">
        <div class="card-title-row">
            <span class="name">{plugin.name}</span>
            <span class="trust trust--{plugin.trust_level}">{plugin.trust_level}</span>
        </div>
        <span class="version">v{plugin.version} · by {plugin.author}</span>
    </div>

    <p class="description">{plugin.description}</p>

    <div class="card-footer">
        <div class="tags">
            {#each plugin.tags as tag}
                <span class="tag">{tag}</span>
            {/each}
        </div>
        <button
            class="install-btn"
            class:installed
            class:installing
            disabled={installing}
            on:click={() => dispatch("toggle")}
        >
            {installing ? "Installing…" : installed ? "Uninstall" : "Install"}
        </button>
    </div>
</div>

<style lang="scss">
.card {
    background: rgba(255,255,255,0.04);
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 10px;
    padding: 1rem;
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    transition: border-color 0.15s;
    &:hover {
        border-color: rgba(255,255,255,0.15);
    }
}

.card-header {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
}

.card-title-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
}

.name {
    font-size: 0.95rem;
    font-weight: 700;
    color: #fff;
    letter-spacing: 0.02em;
}

.version {
    font-size: 0.72rem;
    color: rgba(255,255,255,0.35);
}

.trust {
    font-size: 0.65rem;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    padding: 2px 7px;
    border-radius: 4px;

    &--verified {
        background: rgba(138,200,50,0.15);
        border: 1px solid rgba(138,200,50,0.4);
        color: #8AC832;
    }
    &--community {
        background: rgba(82,254,254,0.1);
        border: 1px solid rgba(82,254,254,0.35);
        color: #52fefe;
    }
    &--experimental {
        background: rgba(255,180,50,0.1);
        border: 1px solid rgba(255,180,50,0.35);
        color: #FFB432;
    }
}

.description {
    margin: 0;
    font-size: 0.8rem;
    color: rgba(255,255,255,0.55);
    line-height: 1.45;
    flex: 1;
}

.card-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    margin-top: 0.2rem;
}

.tags {
    display: flex;
    gap: 0.3rem;
    flex-wrap: wrap;
}

.tag {
    font-size: 0.65rem;
    color: rgba(255,255,255,0.3);
    background: rgba(255,255,255,0.05);
    border: 1px solid rgba(255,255,255,0.08);
    border-radius: 4px;
    padding: 1px 6px;
}

.install-btn {
    flex-shrink: 0;
    font-size: 0.73rem;
    font-weight: 700;
    letter-spacing: 0.04em;
    padding: 5px 14px;
    border-radius: 6px;
    cursor: pointer;
    transition: all 0.15s;
    border: 1px solid rgba(82,254,254,0.5);
    background: rgba(82,254,254,0.1);
    color: #52fefe;

    &:hover {
        background: rgba(82,254,254,0.18);
    }

    &.installed {
        border-color: rgba(255,255,255,0.15);
        background: rgba(255,255,255,0.05);
        color: rgba(255,255,255,0.4);

        &:hover {
            border-color: rgba(255,100,100,0.4);
            background: rgba(255,100,100,0.08);
            color: #ff6464;
        }
    }

    &.installing {
        border-color: rgba(255,255,255,0.1);
        background: rgba(255,255,255,0.03);
        color: rgba(255,255,255,0.25);
        cursor: not-allowed;
    }

    &:disabled {
        cursor: not-allowed;
    }
}
</style>
