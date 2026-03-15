<script lang="ts">
    import { translations, translate } from "@/stores"
    $: t = (key: string) => translate($translations, key)
</script>

<nav>
    <a href="/">{t("nav-main")}</a>
    <a href="/commands">{t("nav-commands")}</a>
    <a href="/scripts">{t("nav-scripts")}</a>
    <a href="/marketplace">{t("nav-marketplace")}</a>
    <a href="/settings">{t("nav-settings")}</a>
</nav>
