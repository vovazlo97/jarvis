<script lang="ts">
    import { onMount } from "svelte"
    import { invoke } from "@tauri-apps/api/core"
    import { open } from "@tauri-apps/plugin-dialog"
    import { Space } from "@svelteuidev/core"
    import { Reload } from "radix-icons-svelte"

    import HDivider from "@/components/elements/HDivider.svelte"
    import Footer from "@/components/Footer.svelte"
    import MarketplaceCard from "@/components/MarketplaceCard.svelte"

    // ── Types ────────────────────────────────────────────────────────────────────

    interface RegistryEntry {
        id: string
        name: string
        description: string
        version: string
        author: string
        tags: string[]
        trust_level: string
        homepage: string | null
        download_url: string
        checksum_sha256: string
        min_jarvis_version: string
        published_at: string
    }

    const CATEGORIES = ["All", "Automation", "Audio", "Scripts"]

    // ── State ────────────────────────────────────────────────────────────────────

    let plugins: RegistryEntry[] = []
    let installedIds: Set<string> = new Set()
    let loading = false
    let fetchError = ""
    let installing: Set<string> = new Set()
    let search = ""
    let activeCategory = "All"
    let successMsg = ""
    let errorMsg = ""

    // Manual install state
    let manualUrl = ""
    let manualId = ""

    $: filtered = plugins.filter(p => {
        const q = search.trim().toLowerCase()
        const matchSearch = !q
            || p.name.toLowerCase().includes(q)
            || p.description.toLowerCase().includes(q)
            || p.tags.some(t => t.includes(q))
        return matchSearch
    })

    // ── Lifecycle ─────────────────────────────────────────────────────────────────

    onMount(async () => {
        await loadInstalled()
        await loadRegistry()
    })

    async function loadInstalled() {
        try {
            const ids = await invoke<string[]>("list_installed_plugins")
            installedIds = new Set(ids)
        } catch {
            installedIds = new Set()
        }
    }

    async function loadRegistry() {
        loading = true
        fetchError = ""
        try {
            plugins = await invoke<RegistryEntry[]>("fetch_marketplace")
        } catch (e) {
            fetchError = String(e)
        } finally {
            loading = false
        }
    }

    // ── Actions ───────────────────────────────────────────────────────────────────

    async function handleInstall(entry: RegistryEntry) {
        installing = new Set([...installing, entry.id])
        errorMsg = ""
        try {
            await invoke("install_plugin", { entry })
            installedIds = new Set([...installedIds, entry.id])
            flash(`Plugin "${entry.name}" installed`)
        } catch (e) {
            errorMsg = String(e)
        } finally {
            installing = new Set([...installing].filter(x => x !== entry.id))
        }
    }

    async function handleUninstall(id: string) {
        errorMsg = ""
        try {
            await invoke("uninstall_plugin", { id })
            const next = new Set(installedIds)
            next.delete(id)
            installedIds = next
            flash(`Plugin "${id}" removed`)
        } catch (e) {
            errorMsg = String(e)
        }
    }

    async function handleZipInstall() {
        errorMsg = ""
        try {
            const path = await open({ filters: [{ name: "ZIP", extensions: ["zip"] }] })
            if (!path) return
            await invoke("install_plugin_from_zip", { path })
            await loadInstalled()
            flash("Plugin installed from ZIP")
        } catch (e) {
            errorMsg = String(e)
        }
    }

    async function handleUrlInstall() {
        if (!manualUrl.trim() || !manualId.trim()) {
            errorMsg = "Please enter both a URL and a plugin ID"
            return
        }
        errorMsg = ""
        try {
            await invoke("install_plugin_from_url", { url: manualUrl.trim(), pluginId: manualId.trim() })
            await loadInstalled()
            flash(`Plugin "${manualId}" installed from URL`)
            manualUrl = ""
            manualId = ""
        } catch (e) {
            errorMsg = String(e)
        }
    }

    function flash(msg: string) {
        successMsg = msg
        setTimeout(() => { successMsg = "" }, 3500)
    }
</script>

<!-- ── Toasts ─────────────────────────────────────────────────────────────────── -->
{#if successMsg}
    <div class="toast success">{successMsg}</div>
{/if}
{#if errorMsg}
    <div class="toast error">{errorMsg}</div>
{/if}

<Space h="xl" />

<!-- ── Header ─────────────────────────────────────────────────────────────────── -->
<div class="page-header">
    <div>
        <h2 class="page-title">Marketplace</h2>
        <p class="page-sub">{filtered.length} of {plugins.length} plugins</p>
    </div>
    <button class="icon-btn" title="Refresh" on:click={async () => { await loadInstalled(); await loadRegistry() }}>
        <Reload size={16} />
    </button>
</div>

<!-- ── Search + Filters ───────────────────────────────────────────────────────── -->
<div class="toolbar">
    <input
        class="search-input"
        bind:value={search}
        placeholder="Search plugins…"
        type="search"
    />
    <div class="categories">
        {#each CATEGORIES as cat}
            <button
                class="cat-btn"
                class:active={activeCategory === cat}
                on:click={() => activeCategory = cat}
            >
                {cat}
            </button>
        {/each}
    </div>
</div>

<!-- ── Manual install ─────────────────────────────────────────────────────────── -->
<details class="manual-install" open={!!fetchError}>
    <summary>Install from file or URL</summary>
    <div class="manual-body">
        <button class="cat-btn" on:click={handleZipInstall}>Install from ZIP</button>
        <div class="url-row">
            <input bind:value={manualUrl} placeholder="ZIP download URL…" class="search-input" />
            <input bind:value={manualId} placeholder="plugin-id" class="search-input short" />
            <button class="cat-btn active" on:click={handleUrlInstall}>Install</button>
        </div>
    </div>
</details>

<Space h="md" />

<!-- ── Plugin grid ────────────────────────────────────────────────────────────── -->
{#if loading}
    <div class="empty-state">
        <p>Loading plugins…</p>
    </div>
{:else if fetchError}
    <div class="empty-state error-state">
        {#if fetchError.includes("registry_unavailable")}
            <p>Marketplace registry is not yet available</p>
            <p class="error-detail">The online registry hasn't launched yet. Use manual install below to install plugins from a ZIP file or URL.</p>
        {:else}
            <p>Failed to load registry</p>
            <p class="error-detail">{fetchError}</p>
        {/if}
        <button class="cat-btn active" on:click={loadRegistry}>Retry</button>
    </div>
{:else if filtered.length === 0}
    <div class="empty-state">
        <p>No plugins found for "<strong>{search || activeCategory}</strong>"</p>
        <button class="cat-btn active" on:click={() => { search = ""; activeCategory = "All" }}>
            Clear filters
        </button>
    </div>
{:else}
    <div class="plugin-grid">
        {#each filtered as plugin (plugin.id)}
            <MarketplaceCard
                {plugin}
                installed={installedIds.has(plugin.id)}
                installing={installing.has(plugin.id)}
                on:toggle={() => installedIds.has(plugin.id)
                    ? handleUninstall(plugin.id)
                    : handleInstall(plugin)}
            />
        {/each}
    </div>
{/if}

<HDivider />
<Footer />

<style lang="scss">
// ── Page ──────────────────────────────────────────────────────────────────────

.page-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    margin-bottom: 0.75rem;
}
.page-title {
    margin: 0;
    font-size: 1.25rem;
    font-weight: 700;
    color: #fff;
    letter-spacing: 0.04em;
    text-transform: uppercase;
}
.page-sub {
    margin: 0.1rem 0 0;
    font-size: 0.75rem;
    color: rgba(255,255,255,0.35);
}
.icon-btn {
    background: rgba(255,255,255,0.06);
    border: 1px solid rgba(255,255,255,0.1);
    border-radius: 6px;
    color: rgba(255,255,255,0.5);
    cursor: pointer;
    padding: 5px 7px;
    display: flex;
    align-items: center;
    transition: all 0.15s;
    &:hover { color: #fff; background: rgba(255,255,255,0.1); }
}

// ── Toasts ────────────────────────────────────────────────────────────────────

.toast {
    padding: 0.6rem 1rem;
    border-radius: 8px;
    font-size: 0.8rem;
    margin-bottom: 0.5rem;
    &.success {
        background: rgba(138,200,50,0.15);
        border: 1px solid rgba(138,200,50,0.4);
        color: #8AC832;
    }
    &.error {
        background: rgba(255,80,80,0.12);
        border: 1px solid rgba(255,80,80,0.4);
        color: #ff6464;
    }
}
.empty-state {
    text-align: center;
    padding: 3rem 1rem;
    color: rgba(255,255,255,0.35);
    font-size: 0.85rem;
    p { margin: 0 0 1rem; }
    strong { color: rgba(255,255,255,0.6); }
    &.error-state p:first-child { color: rgba(255,255,255,0.6); }
}
.error-detail {
    font-size: 0.72rem;
    color: rgba(255,100,100,0.7) !important;
    word-break: break-all;
    max-width: 400px;
    margin: 0 auto 1rem !important;
}

// ── Toolbar ───────────────────────────────────────────────────────────────────

.toolbar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    flex-wrap: wrap;
}
.search-input {
    flex: 1;
    min-width: 160px;
    background: rgba(255,255,255,0.05);
    border: 1px solid rgba(255,255,255,0.1);
    border-radius: 8px;
    color: #fff;
    font-size: 0.83rem;
    padding: 0.45rem 0.75rem;
    outline: none;
    font-family: inherit;
    transition: border-color 0.15s;
    &::placeholder { color: rgba(255,255,255,0.25); }
    &:focus { border-color: rgba(82,254,254,0.4); }
    &.short { flex: 0 0 120px; min-width: 0; }
}
.categories {
    display: flex;
    gap: 0.35rem;
    flex-wrap: wrap;
}
.cat-btn {
    background: rgba(255,255,255,0.05);
    border: 1px solid rgba(255,255,255,0.1);
    border-radius: 6px;
    color: rgba(255,255,255,0.45);
    cursor: pointer;
    font-size: 0.73rem;
    font-weight: 600;
    letter-spacing: 0.03em;
    padding: 5px 12px;
    transition: all 0.15s;
    &:hover { color: #fff; border-color: rgba(255,255,255,0.2); }
    &.active {
        background: rgba(82,254,254,0.1);
        border-color: rgba(82,254,254,0.4);
        color: #52fefe;
    }
}

// ── Manual install ────────────────────────────────────────────────────────────

.manual-install {
    margin-top: 0.75rem;
    border: 1px solid rgba(255,255,255,0.07);
    border-radius: 8px;
    padding: 0.5rem 0.75rem;

    summary {
        cursor: pointer;
        font-size: 0.75rem;
        color: rgba(255,255,255,0.35);
        user-select: none;
        &:hover { color: rgba(255,255,255,0.6); }
    }
}
.manual-body {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    padding-top: 0.6rem;
}
.url-row {
    display: flex;
    gap: 0.5rem;
    flex-wrap: wrap;
    align-items: center;
}

// ── Grid ─────────────────────────────────────────────────────────────────────

.plugin-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 0.9rem;
}
</style>
