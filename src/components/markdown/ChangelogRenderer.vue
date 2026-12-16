<script setup lang="ts">
import { h, ref, VNode } from 'vue';

import { Root, RootContent } from 'mdast';

import { Utils } from '@/utils';
import { FontAwesome } from '../ui/icons/index.ts';
import { AppTooltip } from '@/components/ui/tooltip/index.ts';

import HStack from '../ui/view/HStack.vue';
import VStack from '../ui/view/VStack.vue';
import Image from '../ui/widgets/Image.vue';
import MofuChatBrand from '../ui/MofuChatBrand.vue';
import Switch from '../ui/widgets/Switch.vue';
import CollapsedPanel from '../ui/CollapsedPanel.vue';
import SpoilerRenderer from './SpoilerRenderer.vue';

const { root } = defineProps<{
    root: Root | RootContent
}>();

function renderMarkdown(node: Root | RootContent): VNode[] {
    switch (node.type) {
        case "root": {
            const root = node as Root;
            return root.children.flatMap(n => renderMarkdown(n));
        }

        case "html": { 
            return [];
        }

        case "thematicBreak": {
            return [
                h(VStack, {
                    class: "my-3"
                }, () => h("div", {
                    class: "h-1 bg-accent-indicator rounded-full opacity-20"
                }))
            ]
        }

        case "heading": {
            if (node.depth === 1) {
                return [
                    h(MofuChatBrand, {
                        version: node.children.find(c => c.type === "text")?.value,
                        class: "text-[1.2em] mt-1 mb-2 font-black"
                    })
                ];
            }

            if (node.depth === 2) {
                return [
                    h("h2", { 
                        class: "font-black text-[1.15em] mt-1"
                    }, () => [
                        node.children.flatMap(c => renderMarkdown(c))
                    ])
                ];
            }

            return [];
        }

        case "list": { 
            return [
                h(node.ordered ? "ol" : "ul", {
                    
                }, () => node.children.flatMap(c => {
                    return renderMarkdown(c);
                }))
            ];
        }

        case "listItem": { 
            if (node.checked === null) {
                return [
                    h("li", {}, () => node.children.flatMap(c => renderMarkdown(c)))
                ];
            }

            return [
                h("li", {
                    class: "flex flex-row gap-2 -ml-5"
                }, () => [
                    h(Switch, { modelValue: node.checked!, "onUpdate:modelValue": () => {} }),
                    h("span", {}, () => node.children.flatMap(c => renderMarkdown(c)))
                ])
            ]
        }

        case "emphasis": {
            return [
                h("span", { class: "italic" }, () => node.children.flatMap(c => renderMarkdown(c)))
            ];
        }

        case "strong": {
            return [
                h("span", { class: "font-black" }, () => node.children.flatMap(c => renderMarkdown(c)))
            ];
        }

        case "delete": { 
            return [
                h("span", { class: "line-through" }, () => node.children.flatMap(c => renderMarkdown(c)))
            ];
        }

        case "image": { 
            return [
                h(Image, {
                    class: "inline-flex rounded-xl",
                    src: node.url,
                    alt: node.alt ?? undefined,
                })
            ];
        }

        case "link": {
            return [
                h(AppTooltip.Root, {
                    positionArea: "top"
                }, () => [
                    h(AppTooltip.Activator, {}, () => [
                        h("a", {
                            href: node.url,
                            target: "_blank",
                            class: "underline underline-offset-3 decoration-accent-text outline-accent-500"
                        }, () => {
                            return node.children.flatMap(c => renderMarkdown(c));
                        })
                    ]),
                    h(AppTooltip.Content, {}, () => [
                        node.url
                    ])
                ])
            ];
        }

        case "callout": {
            return [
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
            ];
        }

        case "blockquote": {
            return [
                h(HStack, {
                    spacing: 5,
                    class: "my-1 py-4 px-5 bg-accent-subtle-bg-1 rounded-2xl"
                }, () => [
                    h("div", {
                        class: "w-1 bg-accent-indicator rounded-full my-1 opacity-30"
                    }),
                    h("blockquote", {
                        class: "text-xl"
                    }, () => {
                        return node.children.flatMap(c => renderMarkdown(c));
                    })
                ])
            ];
        }

        case "paragraph": {
            return [
                h("p", {}, () => node.children.flatMap(c => {
                    if (c.type === "break") return [h("br")];
                    return renderMarkdown(c);
                }))
            ];
        }

        case "text": {
            const nodes = [];
            let insertBreak = false;
            for (const line of node.value.split("\n")) {
                if (insertBreak) {
                    nodes.push(h("br"));
                }
                insertBreak = true;

                nodes.push(h("span", {}, () => line));
            }

            return nodes;
        }

        case "table": {
            return [h("table", {
                class: "rounded-xl outline outline-accent-200 divide-y-1 overflow-clip"
            }, () => {
                return node.children.flatMap(c => renderMarkdown(c))
            })];
        }

        case "tableRow": { 
            return [h("tr", {
                class: "first:bg-accent-subtle-bg-1 first:font-black border-accent-600 border-accent-alpha-20 divide-x-1"
            }, () => {
                return node.children.flatMap(c => renderMarkdown(c))
            })];
        }

        case "tableCell": { 
            return [h("td", {
                class: "px-3 pb-1.5 pt-2 border-accent-600 border-accent-alpha-20"
            }, () => {
                return node.children.flatMap(c => renderMarkdown(c))
            })];
        }

        case "inlineCode": {
            return [
                h("code", {
                    class: "bg-accent-subtle-bg-1 px-1 py-0.5 rounded-md border border-accent-500 border-accent-alpha-20 text-accent-text text-sm"
                }, () => {
                    return node.value;
                })
            ];
        }

        case "code": { 
            const supported = ["mofu-release", "mofu-collapse"];
            if (!node.meta || !supported.includes(node.meta)) {
                return [
                    h("pre", {
                        class: "bg-accent-subtle-bg-1 px-4 py-2 rounded-xl border border-accent-500 border-accent-alpha-20 text-accent-text overflow-auto"
                    }, () => {
                        return node.value;
                    })
                ];
            }

            const root = Utils.parseMarkdown(node.value);

            if (node.meta === "mofu-release") {
                return [
                    h("div", {
                        class: "version"
                    }, () => renderMarkdown(root))
                ];
            }

            if (node.meta === "mofu-collapse") {
                return [
                    h(CollapsedPanel, {
                        label: "釋出前更新記錄",
                        class: "pre-beta-panel"
                    }, () => h(VStack, {
                        spacing: 4,
                        class: "py-4"
                    }, () => [
                        renderMarkdown(root)
                    ]))
                ]
            }

            return [];
        }

        // MARK: - Discord extensions

        case "spoiler": {
            return [
                h(SpoilerRenderer, { node })
            ]
        }

        case "subtext": { 
            return [
                h("span", {
                    class: "opacity-60 text-sm"
                }, () => node.children.flatMap(c => renderMarkdown(c)))
            ]
        }

    }

    console.log(node);

    return [];
}
</script>

<template>
    <component :is="() => renderMarkdown(root)" />
</template>