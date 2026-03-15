<script lang="ts">
    import { Space } from "@svelteuidev/core"
    import { Reload } from "radix-icons-svelte"

    import HDivider from "@/components/elements/HDivider.svelte"
    import Footer from "@/components/Footer.svelte"
    import MarketplaceCard from "@/components/MarketplaceCard.svelte"

    // ── Types ────────────────────────────────────────────────────────────────────

    interface Plugin {
        id: string
        name: string
        description: string
        version: string
        author: string
        category: string
        tags: string[]
        trust_level: "verified" | "community" | "experimental"
        homepage: string | null
    }

    // ── Mock data ────────────────────────────────────────────────────────────────

    const ALL_PLUGINS: Plugin[] = [
        {
            id: "hello-world",
            name: "Hello World",
            description: "Greets the user by name — demonstrates Lua slots and notify API",
            version: "1.0.0",
            author: "jarvis-community",
            category: "Scripts",
            tags: ["demo", "lua"],
            trust_level: "verified",
            homepage: "https://github.com/vovazlo97/jarvis",
        },
        {
            id: "system-info",
            name: "System Info",
            description: "Reports CPU load and RAM usage via jarvis.sysinfo Lua API",
            version: "1.0.0",
            author: "jarvis-community",
            category: "Automation",
            tags: ["demo", "lua", "system"],
            trust_level: "verified",
            homepage: "https://github.com/vovazlo97/jarvis",
        },
        {
            id: "automation-stub",
            name: "Automation Stub",
            description: "Reference plugin demonstrating HTTP requests and process spawn patterns",
            version: "1.0.0",
            author: "jarvis-community",
            category: "Automation",
            tags: ["http", "automation"],
            trust_level: "community",
            homepage: "https://github.com/vovazlo97/jarvis",
        },
        {
            id: "spotify-control",
            name: "Spotify Control",
            description: "Control Spotify playback — play, pause, next, previous, volume",
            version: "0.9.2",
            author: "devuser42",
            category: "Audio",
            tags: ["spotify", "audio", "media"],
            trust_level: "community",
            homepage: null,
        },
        {
            id: "wake-on-lan",
            name: "Wake on LAN",
            description: "Send magic packets to wake up computers on your local network",
            version: "1.2.0",
            author: "netplugins",
            category: "Automation",
            tags: ["network", "lan"],
            trust_level: "experimental",
            homepage: null,
        },
    ]

    const CATEGORIES = ["All", "Automation", "Audio", "Scripts"]

    // ── State ────────────────────────────────────────────────────────────────────

    let search = ""
    let activeCategory = "All"
    let installedIds: Set<string> = new Set()
    let successMsg = ""

    $: filtered = ALL_PLUGINS.filter(p => {
        const matchCat = activeCategory === "All" || p.category === activeCategory
        const q = search.trim().toLowerCase()
        const matchSearch = !q
            || p.name.toLowerCase().includes(q)
            || p.description.toLowerCase().includes(q)
            || p.tags.some(t => t.includes(q))
        return matchCat && matchSearch
    })

    // ── Actions ───────────────────────────────────────────────────────────────────

    function toggleInstall(id: string) {
        const next = new Set(installedIds)
        if (next.has(id)) {
            next.delete(id)
            flash(`Plugin "${id}" uninstalled`)
        } else {
            next.add(id)
            flash(`Plugin "${id}" installed`)
        }
        installedIds = next
    }

    function flash(msg: string) {
        successMsg = msg
        setTimeout(() => { successMsg = "" }, 3500)
    }
</script>

<!-- ── Toast ──────────────────────────────────────────────────────────────────── -->
{#if successMsg}
    <div class="toast success">{successMsg}</div>
{/if}

<Space h="xl" />

<!-- ── Header ─────────────────────────────────────────────────────────────────── -->
<div class="page-header">
    <div>
        <h2 class="page-title">Marketplace</h2>
        <p class="page-sub">{filtered.length} of {ALL_PLUGINS.length} plugins</p>
    </div>
    <button class="icon-btn" title="Refresh" on:click={() => { search = ""; activeCategory = "All" }}>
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

<Space h="md" />

<!-- ── Plugin grid ────────────────────────────────────────────────────────────── -->
{#if filtered.length === 0}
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
                on:toggle={() => toggleInstall(plugin.id)}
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

// ── Toast ─────────────────────────────────────────────────────────────────────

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
}
.empty-state {
    text-align: center;
    padding: 3rem 1rem;
    color: rgba(255,255,255,0.35);
    font-size: 0.85rem;
    p { margin: 0 0 1rem; }
    strong { color: rgba(255,255,255,0.6); }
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

// ── Grid ─────────────────────────────────────────────────────────────────────

.plugin-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
    gap: 0.9rem;
}
</style>
