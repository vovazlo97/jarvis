<script lang="ts">
    import { onMount } from "svelte"
    import { invoke } from "@tauri-apps/api/core"
    import { translations, translate } from "@/stores"

    $: t = (key: string) => translate($translations, key)

    interface RegistryEntry {
        id: string
        name: string
        version: string
        description: string
        author: string
        trust_level: "verified" | "community" | "experimental"
        download_url: string
        checksum_sha256: string
        tags: string[]
        min_jarvis_version: string
        homepage: string | null
        published_at: string
    }

    let plugins: RegistryEntry[] = []
    let loading = true
    let error: string | null = null
    let installedIds: Set<string> = new Set()
    let installingId: string | null = null
    let statusMessage: string | null = null

    onMount(async () => {
        await loadRegistry()
        try {
            const installed: string[] = await invoke("list_installed_plugins")
            installedIds = new Set(installed)
        } catch {
            installedIds = new Set()
        }
    })

    async function loadRegistry() {
        loading = true
        error = null
        try {
            plugins = await invoke("fetch_marketplace")
        } catch (e) {
            error = String(e)
        } finally {
            loading = false
        }
    }

    async function installPlugin(entry: RegistryEntry) {
        installingId = entry.id
        statusMessage = null
        try {
            await invoke("install_plugin", { entry })
            installedIds = new Set([...installedIds, entry.id])
            statusMessage = t("marketplace-install-success")
        } catch (e) {
            statusMessage = `${t("marketplace-install-error")} ${e}`
        } finally {
            installingId = null
        }
    }

    function trustClass(level: string): string {
        return ({
            verified: "trust-verified",
            community: "trust-community",
            experimental: "trust-experimental",
        } as Record<string, string>)[level] ?? "trust-experimental"
    }

    function trustLabel(level: string): string {
        return t(`marketplace-trust-${level}`)
    }
</script>

<div class="marketplace">
    <h1>{t("marketplace-title")}</h1>

    {#if statusMessage}
        <div class="status-banner">{statusMessage}</div>
    {/if}

    {#if loading}
        <p class="info">{t("marketplace-loading")}</p>
    {:else if error}
        <p class="error">{t("marketplace-error")}</p>
        <p class="error-detail">{error}</p>
        <button on:click={loadRegistry}>{t("marketplace-retry")}</button>
    {:else}
        <div class="plugin-grid">
            {#each plugins as plugin (plugin.id)}
                <div class="plugin-card">
                    <div class="card-header">
                        <span class="plugin-name">{plugin.name}</span>
                        <span class="trust-badge {trustClass(plugin.trust_level)}">
                            {trustLabel(plugin.trust_level)}
                        </span>
                    </div>
                    <p class="plugin-desc">{plugin.description}</p>
                    <div class="plugin-meta">
                        <span>v{plugin.version}</span>
                        <span>{t("marketplace-by")} {plugin.author}</span>
                        <span>{t("marketplace-requires")} v{plugin.min_jarvis_version}+</span>
                    </div>
                    <div class="plugin-tags">
                        {#each plugin.tags as tag}
                            <span class="tag">{tag}</span>
                        {/each}
                    </div>
                    <div class="card-actions">
                        {#if installedIds.has(plugin.id)}
                            <button disabled class="btn-installed">{t("marketplace-installed")}</button>
                        {:else if installingId === plugin.id}
                            <button disabled class="btn-installing">{t("marketplace-installing")}</button>
                        {:else}
                            <button on:click={() => installPlugin(plugin)} class="btn-install">
                                {t("marketplace-install")}
                            </button>
                        {/if}
                        {#if plugin.homepage}
                            <a href={plugin.homepage} target="_blank" rel="noreferrer" class="homepage-link">
                                GitHub
                            </a>
                        {/if}
                    </div>
                </div>
            {/each}
        </div>
    {/if}
</div>

<style>
    .marketplace {
        padding: 1.5rem;
        max-width: 960px;
        margin: 0 auto;
    }
    h1 {
        font-size: 1.4rem;
        letter-spacing: 0.1em;
        margin-bottom: 1.5rem;
        color: #e0e0e0;
    }
    .plugin-grid {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
        gap: 1rem;
    }
    .plugin-card {
        background: rgba(255,255,255,0.04);
        border: 1px solid rgba(255,255,255,0.08);
        border-radius: 8px;
        padding: 1rem;
        display: flex;
        flex-direction: column;
        gap: 0.5rem;
    }
    .card-header {
        display: flex;
        justify-content: space-between;
        align-items: center;
    }
    .plugin-name {
        font-weight: 600;
        font-size: 1rem;
        color: #fff;
    }
    .trust-badge {
        font-size: 0.65rem;
        padding: 2px 6px;
        border-radius: 4px;
        font-weight: 600;
        letter-spacing: 0.05em;
    }
    .trust-verified   { background: #1a5c2e; color: #4ade80; }
    .trust-community  { background: #1a3a5c; color: #60a5fa; }
    .trust-experimental { background: #3d2a00; color: #fb923c; }
    .plugin-desc {
        font-size: 0.85rem;
        color: #aaa;
        line-height: 1.4;
    }
    .plugin-meta {
        display: flex;
        gap: 0.75rem;
        font-size: 0.75rem;
        color: #666;
        flex-wrap: wrap;
    }
    .plugin-tags {
        display: flex;
        gap: 0.4rem;
        flex-wrap: wrap;
    }
    .tag {
        background: rgba(255,255,255,0.07);
        border-radius: 3px;
        padding: 1px 6px;
        font-size: 0.7rem;
        color: #888;
    }
    .card-actions {
        display: flex;
        gap: 0.5rem;
        margin-top: 0.5rem;
        align-items: center;
    }
    button {
        padding: 0.4rem 0.9rem;
        border-radius: 4px;
        border: none;
        cursor: pointer;
        font-size: 0.8rem;
        font-weight: 600;
    }
    .btn-install     { background: #2563eb; color: #fff; }
    .btn-install:hover { background: #1d4ed8; }
    .btn-installed   { background: #1a5c2e; color: #4ade80; cursor: default; }
    .btn-installing  { background: #444; color: #aaa; cursor: default; }
    .homepage-link {
        font-size: 0.75rem;
        color: #60a5fa;
        text-decoration: none;
    }
    .homepage-link:hover { text-decoration: underline; }
    .info  { color: #888; }
    .error { color: #f87171; }
    .error-detail { font-size: 0.8rem; color: #666; font-family: monospace; }
    .status-banner {
        background: rgba(74, 222, 128, 0.1);
        border: 1px solid #4ade80;
        border-radius: 6px;
        padding: 0.5rem 1rem;
        color: #4ade80;
        font-size: 0.85rem;
        margin-bottom: 1rem;
    }
</style>
