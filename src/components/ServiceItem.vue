<script setup lang="ts">
import { Button, Switch } from "@/components/ui/widgets";
import { FontAwesome } from "@/components/ui/icons";
import { DragDropContext } from "@vuetify/v0";
import { watch, onBeforeUnmount, useTemplateRef, ref, computed } from "vue";
import type { Service } from "@/stores/config";
import { AppMenu } from "@/components/ui/menu";
import { AppPopover } from "@/components/ui/popover";
import ColorPicker from "@/components/ui/widgets/ColorPicker.vue";
import { ConfigStore } from "@/stores/config";
import { AppAlertDialog } from "@/components/ui/dialog/index.ts";
import { useDebouncedComputed, useTheme } from "@/composables/index.ts";
import { Backend, Commands } from "@/backend";
import HStack from "./ui/view/HStack.vue";
import MofuChatBrand from "./ui/MofuChatBrand.vue";
import MofuChatIcon from "./ui/MofuChatIcon.vue";

type Item = Service;
type Kinds = { type: "item", value: Item };

const { dnd , item } = defineProps<{
    dnd: DragDropContext<Kinds>,
    item: Item,
}>();

const el = useTemplateRef<HTMLElement>("el");

const ticket = dnd.draggables.register({
    el,
    type: "item",
    value: item
});

const deleteConfirmShown = ref(false);

function getClasses() {
    const defaults = "divide-x-1 border-[#0002] *:border-[#0002] bg-white dark:bg-accent-800 grid grid-cols-subgrid col-span-7 rounded-lg".split(" ");

    if (ticket.isDragging.value) {
        defaults.push("opacity-50");
    }

    return defaults.join(" ");
}

function getHex() {
    const color = serviceColor.value;
    const r = color.r;
    const g = color.g;
    const b = color.b;
    return "#" + [r, g, b].map(c => c.toString(16).padStart(2, "0")).join("");
}

function openInBrowser() {
    Backend.openUrl(item.url);
}

const toBeDeleted = ref(false);

async function deleteService() {
    // First we disable the service
    toBeDeleted.value = true;
    item.enabled = false;
    await ConfigStore.saveConfig();

    if (urlSupported.value) {
        await Commands.toggleChannel(item.id);
    }

    // Then we delete the service
    const config = ConfigStore.config(c => c);
    if (config == null) return;

    const index = config.services.findIndex(c => c.id === item.id);
    if (index == -1) return;

    config.services.splice(index, 1);
    ConfigStore.saveConfig();
}

const serviceName = useDebouncedComputed({
    get() {
        return item.name;
    },
    set(value) {
        item.name = value;
        ConfigStore.saveConfig();
    }
});

const serviceUrl = useDebouncedComputed({
    get() {
        return item.url;
    },
    set(value) {
        item.url = value;
        ConfigStore.saveConfig();
    }
});

const urlSupported = ref(true);

const urlSupportedChecking = ref(false);

async function checkURLSupport() {
    urlSupportedChecking.value = true;
    const supported = await Commands.checkSupportsUrl(item);
    urlSupported.value = supported;
    urlSupportedChecking.value = false;
}

watch(() => item.url, async () => {
    await checkURLSupport();
}, {
    immediate: true
});

const serviceExport = useDebouncedComputed({
    get() {
        return item.write;
    },
    set(value) {
        item.write = value;
        ConfigStore.saveConfig();
    }
}, 500);

const serviceEnabled = useDebouncedComputed({
    get() {
        return item.enabled;
    },
    async set(value) {
        item.enabled = value;

        await checkURLSupport();
        if (!urlSupported.value) {
            item.enabled = false;
            await ConfigStore.saveConfig();
            return;
        }

        await ConfigStore.saveConfig();
        await Commands.toggleChannel(item.id);
    }
});

const serviceSpeech = useDebouncedComputed({
    get() {
        return item.speech;
    },
    set(value) {
        item.speech = value;
        ConfigStore.saveConfig();
    }
}, 500);

const serviceColor = useDebouncedComputed({
    get() {
        return item.color;
    },
    set(value) {
        item.color = value;
        ConfigStore.saveConfig();
    }
}, 500);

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
        <HStack alignment="center" :spacing="3" class="px-3 pl-5">
            <span ref="el" class="px-1"><FontAwesome.GripVertical class="fill-accent-300 h-4" /></span>
            <AppPopover.Root>
                <AppPopover.Activator class="inline-flex group outline-none">
                    <span class="rounded-sm aspect-square w-5 my-2 hover:scale-[1.1] transition cursor-pointer group-focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50" :style="{ background: getHex() }"></span>
                </AppPopover.Activator>

                <AppPopover.Content class="rounded-3xl!">
                    <ColorPicker v-model="serviceColor" @change="(c) => serviceColor = c" />
                </AppPopover.Content>
            </AppPopover.Root>

            <!-- Service name. -->
            <input :class="[textColor, 'grow', 'outline-none']" v-model="serviceName" />
        </HStack>
        <HStack class="justify-stretch">
            <!-- Service URL. -->
            <input class="disabled:opacity-50 disabled:cursor-not-allowed grow px-3 transition" 
                :class="urlSupported ? textColor + ' outline-none' : 'text-red-500 outline outline-red-500'"
                v-model="serviceUrl" 
                :disabled="item.enabled" />
        </HStack>
        <div class="grid grid-cols-subgrid col-span-5">
            <HStack alignment="center" class="justify-center px-3">
                <Switch v-model="serviceSpeech" />
            </HStack>
            <!-- <HStack alignment="center" class="justify-center px-3">
                <Switch />
            </HStack> -->
            <HStack alignment="center" class="justify-center px-3">
                <Switch v-model="serviceExport" />
            </HStack>
            <HStack alignment="center" class="justify-center px-3">
                <Switch :disabled="!urlSupported || urlSupportedChecking || (serviceUrl != item.url)" v-model="serviceEnabled" />
            </HStack>
            <HStack alignment="center" :spacing="3" class="justify-center px-3">
                <!-- <Button disabled>
                  <FontAwesome.Comments class="h-4 fill-white" />
                </Button> -->
                
                <AppMenu.Root>
                    <AppMenu.Activator>
                        <Button>
                            <FontAwesome.Ellipsis class="h-4 fill-white" />
                        </Button>
                    </AppMenu.Activator>

                    <AppMenu.Content>
                        <!-- <AppMenu.Item>{{ $t("general.settings") }}</AppMenu.Item> -->
                        <AppMenu.Item @click="openInBrowser()">{{ $t("menu.services.openInBrowser") }}</AppMenu.Item>
                        <AppMenu.Separator />
                        <AppMenu.Item item-style="destructive" @click="deleteConfirmShown = true">{{ $t("general.actions.remove") }}</AppMenu.Item>
                    </AppMenu.Content>
                </AppMenu.Root>

                <AppAlertDialog.Root v-model="deleteConfirmShown">
                    <AppAlertDialog.Content>
                        <AppAlertDialog.SubContent>
                            <AppAlertDialog.Title>{{ $t("dialogs.serviceRemove.title") }}</AppAlertDialog.Title>
                            <AppAlertDialog.Description>
                                <span>{{ $t("dialogs.serviceRemove.description", [item.name]) }}</span>
                            </AppAlertDialog.Description>
                        </AppAlertDialog.SubContent>
                        <AppAlertDialog.ActionBar>
                            <AppAlertDialog.Cancel>{{ $t("general.actions.cancel") }}</AppAlertDialog.Cancel>
                            <AppAlertDialog.Action @action="deleteService()">{{ $t("general.actions.remove") }}</AppAlertDialog.Action>
                        </AppAlertDialog.ActionBar>
                    </AppAlertDialog.Content>
                </AppAlertDialog.Root>
            </HStack>
        </div>
    </div>

</template>