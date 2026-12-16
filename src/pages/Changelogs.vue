<script setup lang="tsx">
import { Backend } from '@/backend';
import ContainerFrame from '@/components/ContainerFrame.vue';
import ChangelogRenderer from '@/components/markdown/ChangelogRenderer.vue';
import TitleBar from '@/components/TitleBar.vue';
import CollapsedPanel from '@/components/ui/CollapsedPanel.vue';
import VStack from '@/components/ui/view/VStack.vue';
import { PRODUCT_NAME } from '@/constants';
import { Utils } from '@/utils';
import { Root } from 'mdast';
import { defineComponent, h, onMounted, ref, watch } from 'vue';
import { useI18n } from 'vue-i18n';

const i18n = useI18n();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("menu.main.changelogs"));
    loadChangelogs();
}, {
    immediate: true
});

const root = ref<Root | null>(null);
const preRoot = ref<Root | null>(null);

function loadChangelogs() {
    const productNamePattern = /{{\s+PRODUCT_NAME\s+}}/g;

    (async () => {
        try {
            const content = await fetch(`/changelogs/${i18n.locale.value}.md`);
            const text = await content.text();
            if (text.trim().startsWith("<")) throw "";
            root.value = Utils.parseMarkdown(text.replace(productNamePattern, PRODUCT_NAME));
        } catch {
            const content = await fetch("/changelogs/zh-Hant.md");
            const text = await content.text();
            root.value = Utils.parseMarkdown(text.replace(productNamePattern, PRODUCT_NAME));
        }
    })();

    (async () => {
        try {
            const content = await fetch(`/changelogs/pre/${i18n.locale.value}.md`);
            const text = await content.text();
            if (text.trim().startsWith("<")) throw "";
            preRoot.value = Utils.parseMarkdown(text.replace(productNamePattern, PRODUCT_NAME));
        } catch {
            const content = await fetch("/changelogs/pre/zh-Hant.md");
            const text = await content.text();
            preRoot.value = Utils.parseMarkdown(text.replace(productNamePattern, PRODUCT_NAME));
        }
    })();
}
</script>

<style lang="scss">

@layer components {
    .pre-beta-panel {
        width: calc(650px + var(--spacing) * 10);
    }

    .version {
        display: flex;
        flex-direction: column;

        font-size: 14px;
        color: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 30% / 1);
        background: var(--color-accent-subtle-bg-2);
        width: 100%;
        overflow-wrap: break-word;
        min-width: 0;
        max-width: 650px;
        border-radius: calc(var(--spacing) * 3);
        margin-inline: calc(var(--spacing) * 5);
        padding-inline: calc(var(--spacing) * 7);
        padding-block: calc(var(--spacing) * 3);

        &:where(.scheme-only-dark *) {
            color: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 80% / 1);
        }

        h1, h2, h3, h4, h5, h6 {
            font-weight: 900;
        }

        h1 {
            margin-top: 0.25em;
            margin-bottom: 0.5em;
            font-size: 1.2em;
        }

        h2 {
            margin-top: 0.25em;
            font-size: 1.15em;
        }

        ul {
            display: flex;
            flex-direction: column;
            min-width: 0;
            max-width: 100%;

            gap: calc(var(--spacing) * 0.5);
            list-style-type: disc;
            margin-left: calc(var(--spacing) * 4.5);
            margin-block: 0.2em; //calc(var(--spacing) * 0.5); 

            ul {
                font-size: 90%;
                opacity: 70%;
                list-style: circle;
            }

            li {
                position: relative;

                // Ugly hack due to limitations of WebKit (Safari).
                // Since we know outer container here would be `user-select: text`,
                // we can disable `user-select` and then restore that for children
                user-select: none;

                & > * {
                    user-select: text;
                }
            }
        }

        code {
            background: var(--color-accent-subtle-bg-2);
            border: 1px solid var(--color-accent-subtle-bg-3);
            margin-inline: 0.1em;
            padding-inline: 0.33em;
            padding-block: 0.15em;
            border-radius: 0.5em;
            vertical-align: middle;
        }
    }
}
</style>

<template>
    <TitleBar :title="$t('menu.main.changelogs')" />

    <VStack lang="zh-Hant" alignment="center" :spacing="4" class="shrink! select-text py-5 overflow-auto text-accent-700 dark:text-accent-300 wrap-break-word">
        <ChangelogRenderer v-if="root" :root />

        <CollapsedPanel v-if="preRoot" label="釋出前更新記錄" class="pre-beta-panel">
            <VStack :spacing="4" class="py-4">
                <ChangelogRenderer :root="preRoot" />
            </VStack>
        </CollapsedPanel>
    </VStack>
</template>