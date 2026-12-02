<script setup lang="ts">
import { ConfigStore } from "@/stores/config.ts";

import { computed, onBeforeUnmount, ref, useTemplateRef } from "vue";
import { DragDropContext } from "@vuetify/v0";
import { useTheme } from "@/composables";
import { FontAwesome } from "@/components/ui/icons";
import { AppAlertDialog } from "@/components/ui/dialog";
import Button from "@/components/ui/widgets/Button.vue";
import { makeDictRef } from "@/composables/config.ts";
import HStack from "./ui/view/HStack.vue";

type Item = { value: [from: string, to: string], index: number };
type Kinds = { type: "item", value: Item };

const { dnd , item, index } = defineProps<{
    dnd: DragDropContext<Kinds>,
    item: Item["value"],
    index: number,
}>();

const el = useTemplateRef<HTMLElement>("el");

const ticket = dnd.draggables.register({
    el,
    type: "item",
    value: { value: item, index }
});

const deleteConfirmShown = ref(false);

function getClasses() {
    const defaults = "divide-x-1 border-[#0002] bg-white dark:bg-accent-800 grid grid-cols-subgrid col-span-7 rounded-lg overflow-clip".split(" ");

    if (ticket.isDragging.value) {
        defaults.push("opacity-50");
    }

    return defaults.join(" ");
}

function isRegex() {
    return (() => {
        try {
            const target = item[0].startsWith("/") && item[0].lastIndexOf("/") != 0 ?
                new RegExp(item[0].substring(1, item[0].lastIndexOf("/")), item[0].substring(item[0].lastIndexOf("/") + 1)) :
                item[0];

            return typeof target !== "string";
        } catch {
            return false;
        }
    })();
}

function getRuleClasses() {
    return isRegex() ?
        ["border-l-purple-500"] :
        ["border-l-yellow-500"];
}

function deleteEntry() {
    const dict = ConfigStore.dict(d => d.dictionary) ?? [];
    dict.splice(index, 1);
    ConfigStore.saveConfig();
}

const fromText = makeDictRef({
    getFromConfig(container) {
        return container.dictionary[index][0];
    },
    defaultValue() {
        return "";
    },
    debounce: 500,
});

const toText = makeDictRef({
    getFromConfig(container) {
        return container.dictionary[index][1];
    },
    defaultValue() {
        return "";
    },
    debounce: 500,
});

const toBeDeleted = ref(false);

const { isLight, theme, isAccentTheme } = useTheme();

const textColor = computed(() => {
    return isLight.value ? "text-accent-700" : "text-accent-200";
    // const defaultValue = isLight.value ? "text-accent-700" : "text-accent-200";
    // if (isAccentTheme.value) {
    //     return defaultValue;
    // }

    // switch (theme.value) {
    //     case "leonida":
    //         return "text-accent-700";
    //     default:
    //         return defaultValue;
    // }
});

onBeforeUnmount(() => ticket.unregister());
</script>

<template>
    <div v-if="!toBeDeleted" :class="getClasses()">
        <div ref="el" class="border-[#0002] flex flex-row items-center px-2 gap-2 border-l-5" :class="getRuleClasses()">
            <FontAwesome.GripVertical class="fill-accent-300 fill-accent-alpha-50 h-4" />
            <FontAwesome.Asterisk v-if="isRegex()" class="fill-accent-400 h-4" />
            <FontAwesome.T v-else class="fill-accent-400 h-4" />
        </div>
        <div class="border-[#0002] flex flex-row justify-stretch items-stretch">
            <input :class="[textColor, 'text-sm', 'grow', 'px-3 py-2 leading-[1]', 'outline-none']" v-model="fromText" />
        </div>
        <div class="border-[#0002] flex flex-row justify-stretch items-stretch">
            <input :class="[textColor, 'text-sm', 'grow', 'px-3 py-2 leading-[1]', 'outline-none']" v-model="toText" />
        </div>
        <div class="border-[#0002] grid grid-cols-subgrid col-span-1">
            <HStack alignment="center" class="justify-center gap-3 px-3">
                <!-- <Button disabled>
                  <FontAwesome.Comments class="h-4 fill-white" />
                </Button> -->
                
                <Button @click="deleteConfirmShown = true">
                    <FontAwesome.Trash class="h-4 fill-white" />
                </Button>

                <AppAlertDialog.Root v-model="deleteConfirmShown">
                    <AppAlertDialog.Content>
                        <AppAlertDialog.SubContent>
                            <AppAlertDialog.Title>{{ $t("dialogs.speechReplacementRemove.title") }}</AppAlertDialog.Title>
                            <AppAlertDialog.Description>
                                <span>{{ $t("dialogs.speechReplacementRemove.description") }}</span>
                                <div class="text-center pt-5 pb-3">
                                    <span class="inline-block border border-accent-500 border-accent-alpha-50 bg-accent-500 bg-accent-alpha-10 rounded-md px-2 py-1" :class="textColor">{{ item[0] }}</span>
                                    <span class="mx-1">→</span>
                                    <span class="inline-block border border-accent-500 border-accent-alpha-50 bg-accent-500 bg-accent-alpha-10 rounded-md px-2 py-1" :class="textColor">{{ item[1] }}</span>
                                </div>
                            </AppAlertDialog.Description>
                        </AppAlertDialog.SubContent>
                        <AppAlertDialog.ActionBar>
                            <AppAlertDialog.Cancel>{{ $t("general.actions.cancel") }}</AppAlertDialog.Cancel>
                            <AppAlertDialog.Action @click="deleteEntry()">{{ $t("general.actions.remove") }}</AppAlertDialog.Action>
                        </AppAlertDialog.ActionBar>
                    </AppAlertDialog.Content>
                </AppAlertDialog.Root>
            </HStack>
        </div>
    </div>
</template>