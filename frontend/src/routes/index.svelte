<script lang="ts">
    import { onMount, onDestroy } from "svelte"
    import { invoke } from "@tauri-apps/api/core"

    import SearchBar from "@/components/elements/SearchBar.svelte"
    import ArcReactor from "@/components/elements/ArcReactor.svelte"
    import HDivider from "@/components/elements/HDivider.svelte"
    import Stats from "@/components/elements/Stats.svelte"
    import Footer from "@/components/Footer.svelte"
    
    import {
        isJarvisRunning,
        updateJarvisStats,
        enableIpc,
        disableIpc,
        llmResponse,
        translate,
        translations
    } from "@/stores"

    $: t = (key: string) => translate($translations, key)

    let processRunning = false
    let launching = false
    let wasRunning = false  // track previous state

    // LLM Slow Path response toast (ADR-016)
    let llmToast: string | null = null
    let llmToastTimer: ReturnType<typeof setTimeout> | null = null

    llmResponse.subscribe(value => {
        if (value) {
            llmToast = value
            llmResponse.set(null)
            if (llmToastTimer) clearTimeout(llmToastTimer)
            llmToastTimer = setTimeout(() => { llmToast = null }, 10000)
        }
    })

    isJarvisRunning.subscribe((value) => {
        processRunning = value
        if (value) {
            enableIpc()
            wasRunning = true
        } else if (wasRunning) {
            // only disable if it was running before
            disableIpc()
            wasRunning = false
        }
    })

    onMount(() => {
        updateJarvisStats()
    })

    onDestroy(() => {
        disableIpc()
    })

    async function runAssistant() {
        launching = true
        try {
            await invoke("run_jarvis_app")
            setTimeout(async () => {
                await updateJarvisStats()
                launching = false
            }, 2500)
        } catch (err) {
            console.error("Failed to run jarvis-app:", err)
            launching = false
        }
    }
</script>

<div class="app-container assist-page">

    <div class="search search-section">
        <HDivider />
        <SearchBar />
    </div>

    <div class="reactor-section">
        <div class="reactor-wrapper" class:dimmed={!processRunning}>
            <ArcReactor />
        </div>
        
        {#if !processRunning}
            <div class="offline-badge">
                <span class="offline-icon">⚠</span>
                <span class="offline-text">{t('assistant-not-running')}</span>
                <small>{t('assistant-offline-hint')}</small>
            </div>
            <button 
                class="start-button" 
                on:click={runAssistant}
                disabled={launching}
            >
                {launching ? t('btn-starting') : t('btn-start')}
            </button>
        {/if}
    </div>

    <HDivider noMargin />
    <Stats />
    <Footer />
</div>

{#if llmToast}
<div class="llm-toast" role="alert" aria-live="polite">
    <span class="llm-label">AI:</span>
    <p class="llm-text">{llmToast}</p>
    <button class="llm-close" on:click={() => { llmToast = null; if (llmToastTimer) { clearTimeout(llmToastTimer); llmToastTimer = null } }}>×</button>
</div>
{/if}

<style>
.llm-toast {
    position: fixed;
    bottom: 1.5rem;
    left: 50%;
    transform: translateX(-50%);
    background: #1e2030;
    border: 1px solid #5c7cfa;
    border-radius: 0.5rem;
    padding: 0.75rem 1rem;
    max-width: 80%;
    min-width: 260px;
    display: flex;
    align-items: flex-start;
    gap: 0.5rem;
    z-index: 9999;
    box-shadow: 0 4px 20px rgba(0, 0, 0, 0.5);
    animation: llm-slide-in 0.25s ease;
}
.llm-label {
    font-size: 0.75rem;
    font-weight: 600;
    color: #5c7cfa;
    flex-shrink: 0;
    padding-top: 0.1rem;
}
.llm-text {
    margin: 0;
    font-size: 0.875rem;
    color: #e0e0e0;
    flex: 1;
    line-height: 1.4;
}
.llm-close {
    background: none;
    border: none;
    color: #888;
    cursor: pointer;
    font-size: 1.25rem;
    padding: 0;
    line-height: 1;
    flex-shrink: 0;
}
.llm-close:hover {
    color: #ccc;
}
@keyframes llm-slide-in {
    from { opacity: 0; transform: translateX(-50%) translateY(0.75rem); }
    to   { opacity: 1; transform: translateX(-50%) translateY(0); }
}
</style>