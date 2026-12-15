<script setup lang="ts">
import { h, VNode } from "vue";
import { MofuCommentRenderer } from "@/stores/events";
import { AppTooltip } from "../ui/tooltip";
import LinkIcon from "@/assets/link.svg?component";
import { Backend } from "@/backend";
import Image from "../ui/widgets/Image.vue";
import { useI18n } from "vue-i18n";

const i18n = useI18n();

const { renderer } = defineProps<{
    renderer: MofuCommentRenderer
}>();

const commonClasses = "align-middle";

function render(): VNode | null { 
    switch (renderer.type) {
        case "text":
            return h("span", {
                class: [commonClasses, ""].join(" ").trim()
            }, () => renderer.content);

        case "mention":
            return h("span", {
                class: [commonClasses, "inline-flex bg-accent-600 text-white pl-1.5 pr-2 py-[2px] leading-4 rounded-full before:content-['@'] text-[95%]"].join(" ").trim()
            }, () => renderer.content);

        case "url":
            return h(AppTooltip.Root, {
                class: ["group", "align-middle"]
            }, () => [
                h(AppTooltip.Activator, null, () => [
                    h("span", {
                        class: [commonClasses, "inline-flex bg-accent-600 bg-accent-alpha-30 fill-accent-600 text-accent-600 gap-0.5 pl-1.5 pr-2 py-[2px] leading-4 rounded-full text-[95%] cursor-pointer"].join(" ").trim(),
                        onClick: () => Backend.openUrl(renderer.content)
                    }, () => [
                        h(LinkIcon, {
                            class: ["w-4"]
                        }),
                        i18n.t("general.link")
                    ])
                ]),
                h(AppTooltip.Content, null, () => [
                    h("span", null, () => renderer.content)
                ])
            ]);

        case "emote":
            return h(AppTooltip.Root, {
                class: ["group", "align-middle"]
            }, () => [
                h(AppTooltip.Activator, null, () => [
                    h(Image, {
                        width: "calc(var(--spacing) * 6)",
                        height: "calc(var(--spacing) * 6)",
                        class: [commonClasses, "rounded-sm", ...(renderer.gigantified ? ["group-last:flex group-last:mt-1 group-last:w-15 group-last:h-15"] : [])].join(" ").trim(),
                        src: renderer.url
                    })
                ]),
                h(AppTooltip.Content, null, () => [
                    h("span", null, () => renderer.name)
                ])
            ]);

        case "twitchCheermote":
            return h(AppTooltip.Root, {
                class: ["group", "align-middle"]
            }, () => [
                h(AppTooltip.Activator, null, () => [
                    h("span", {
                        class: ["inline-flex", "px-3", "py-1", "bg-accent-500", "bg-accent-alpha-30", "rounded-full", "gap-1"]
                    }, () => [
                        h(Image, {
                            width: "calc(var(--spacing) * 5)",
                            height: "calc(var(--spacing) * 5)",
                            class: [commonClasses, "rounded-sm"].join(" ").trim(),
                            src: renderer.url
                        }),
                        `${renderer.bits}`
                    ])
                ]),
                h(AppTooltip.Content, null, () => [
                    h("span", null, () => `${renderer.name}${renderer.bits}`)
                ])
            ]);

        default:
            return h("span", () => renderer);
    }
}

</script>

<template>
    <component :is="() => render()" />
</template>
