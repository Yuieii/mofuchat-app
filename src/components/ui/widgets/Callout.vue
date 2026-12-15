<script setup lang="ts">
import { FontAwesome } from '../icons/index.ts';
import HStack from '../view/HStack.vue';
import VStack from '../view/VStack.vue';

/*
h(HStack, {
    spacing: 4,
    class: "my-1 py-4 min-w-0 px-4 bg-accent-subtle-bg-1 rounded-2xl"
}, () => [
    h("div", {
        class: "shrink-0 w-1 bg-accent-indicator rounded-full my-1 opacity-30"
    }),
    h(VStack, {
        class: "min-w-0 shrink!"
    }, () => {
        return [
            h(HStack, {
                alignment: "center",
                spacing: 1,
                class: "self-start bg-accent-text fill-white text-white dark:text-accent-600 dark:fill-accent-600 px-2 py-1 text-sm rounded-sm mb-1 select-none opacity-70"
            }, () => [
                h(FontAwesome.CircleInfo, { class: "w-4" }),
                h("span", {
                    class: "align-middle leading-[1]"
                }, () => node.title ?? "說明")
            ]),
            ...node.children.flatMap(c => renderMarkdown(c))
        ];
    })
])

*/
</script>

<template>
    <HStack :spacing="2" class="my-1 px-3 py-2 min-w-0 bg-accent-subtle-bg-1 rounded-xl">
        <div class="shrink-0 w-1 bg-accent-500 dark:bg-accent-300 bg-accent-alpha-50 rounded-full opacity-30"></div>
        <VStack class="min-w-0 shrink!">
            <HStack alignment="center" :spacing="1" class="self-start bg-accent-700 dark:bg-accent-300 fill-white text-white dark:text-accent-700 dark:fill-accent-700 px-2 py-1 mb-0.5 text-xs rounded-sm select-none opacity-70">
                <FontAwesome.CircleInfo class="w-3" />
                <span class="align-middle leading-[1]">{{ $t("components.callout.tips") }}</span>
            </HStack>
            <div>
                <slot />
            </div>
        </VStack>
    </HStack>
</template>