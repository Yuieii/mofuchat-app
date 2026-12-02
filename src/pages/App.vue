<script setup lang="ts">
import { PRODUCT_NAME, productVersion } from "@/constants.ts";
import { ConfigStore, useConfig } from "@/stores/config.ts";
import { Log } from "@/log.ts";
import { Backend, Commands } from "@/backend";
import { Utils } from "@/utils.ts";
import { EventStore, MofuEvent, useMofuAppEvents, useMofuServiceEvents } from "@/stores/events/index.ts";

import { computed, onMounted, ref } from "vue";
import { useAccentStyle, useTheme, useWindowStyling } from "@/composables/index.ts";

import { AppSplitter } from "@/components/ui/splitter/index.ts";
import ServiceList from "@/components/ServiceList.vue";
import StreamList from "@/components/StreamList.vue";
import EventsView from "@/components/EventsView.vue";
import TitleBar from "@/components/TitleBar.vue";
import Button from "@/components/ui/widgets/Button.vue";
import { AppMenu } from "@/components/ui/menu/index.ts";
import { FontAwesome } from "@/components/ui/icons/index.ts";
import { AppTooltip } from "@/components/ui/tooltip/index.ts";
import NamedPanel from "@/components/ui/NamedPanel.vue";
import { AppAlertDialog } from "../components/ui/dialog";

import "@/assets/scss/style.scss";
import VStack from "@/components/ui/view/VStack.vue";
import HStack from "@/components/ui/view/HStack.vue";

useMofuServiceEvents();

const { eventBus } = useMofuAppEvents();

eventBus.on("commentCleared", data => { 
    EventStore.cleanupEvents();
});

eventBus.on("commentDeleted", data => { 
    const index = EventStore.events.findIndex(c => c.event === "commentCreated" && c.data.data.id === data.id);
    if (index < 0) return;
    EventStore.events.splice(index, 1);
});

const { loaded } = useConfig();

(async () => { 
    await loaded;
    
    const comments = await Commands.fetchCommentsFromMemory();
    
    function createEvent(e: MofuEvent & { key: string }) {
        return e
    };

    EventStore.events.splice(0, 0, ...comments.map(c => createEvent({
        event: "commentCreated",
        data: c,
        key: c.data.id
    })).toSorted((a, b) => {
        if (a.event !== "commentCreated" || b.event !== "commentCreated") return 0;

        const timeA = new Date(a.data.data.timestamp).valueOf();
        const timeB = new Date(b.data.data.timestamp).valueOf();
        return timeA - timeB;
    }));
})();

const logger = Log.createLogger("App");

function openSettings() {
    Commands.openSettingsWindow();
}

function openDebugLogs() {
    Commands.openLogsWindow();
}

function triggerDebug() {
    Commands.triggerDebug();
}

async function openFolder() {
    const dir = await Backend.path.appDataDir();
    await Backend.openPath(dir);
}

function createNewService() {
    // TODO: Leave this to backend?

    const services = ConfigStore.config(c => c.services);
    if (services == null) return;
    services.unshift({
        id: Utils.createUuid(),
        name: "#",
        url: "https://",
        color: { r: 0, g: 0, b: 0 },
        enabled: false,
        speech: false,
    });

    logger.log("Created new service");
}

function clearComments() {
    Commands.clearComments();
}

function stopSpeech() {
    speechSynthesis.cancel();
}

const backendVersion = ref("...");

const { defaultBackground } = useWindowStyling();
const { theme } = useTheme();
const { accentStyle } = useAccentStyle();

const allEvents = computed(() => EventStore.events.toReversed());

const giftEvents = computed(() => allEvents.value
    .filter(e => e.event === "commentCreated" && e.data.data.hasGift));

const redemptionsEvents = computed(() => allEvents.value
    .filter(e => e.event === "commentCreated" && e.data.service === "twitch" && e.data.data.redemption));

const commentsCount = computed(() => {
    const comments = EventStore.events.filter(ev => ev.event === "commentCreated");
    return comments.length;
});

const aboutDialogOpen = ref(false);

onMounted(async () => {
    backendVersion.value = "v" + await Commands.getVersion();
})
</script>

<template>
    <VStack alignment="leading" class="min-h-0 min-w-0 w-screen h-screen max-w-screen max-h-screen overscroll-none overflow-hidden" 
        :class="defaultBackground"
        :style="accentStyle">
        <TitleBar :title="`${PRODUCT_NAME} ${productVersion()}`">
            <template #title>
                <span data-tauri-drag-region>{{ PRODUCT_NAME }}</span>&nbsp;
                <span data-tauri-drag-region class="text-xs opacity-50">{{ productVersion() }}</span>
            </template>

            <template #left>
                <HStack alignment="center" class="divide-x-1 bg-accent-500 text-white fill-white leading-[1] rounded-full text-sm outline-none">
                    <AppTooltip.Root class="group border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button
                                class="focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200"
                                @click="createNewService()">
                                <FontAwesome.Plus class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                          <AppTooltip.Content>
                              <span>{{ $t("general.actions.add") }}</span>
                          </AppTooltip.Content>
                    </AppTooltip.Root>
                </HStack>
                <!-- <Button @click="createNewService()">{{ $t("general.actions.add") }}</Button> -->
            </template>

            <template #right>
                <HStack alignment="center" class="divide-x-1 bg-accent-500 text-white fill-white leading-[1] rounded-full text-sm outline-none">
                    <!-- <AppTooltip.Root class="group border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button 
                                class="focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200"
                                @click="triggerDebug()">
                                <FontAwesome.Poo class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>神秘測試按鈕</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root> -->
                    <!-- <AppTooltip.Root class="group border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button class="focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200">
                                <FontAwesome.AddressBook class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ $t("actions.viewersList") }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root> -->
                    <AppTooltip.Root class="group border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button 
                                class="focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200"
                                @click="stopSpeech()">
                                <FontAwesome.CircleStop class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ $t("actions.stopSpeech") }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root>
                    <AppTooltip.Root class="group border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button 
                                class="focus:outline-2 outline-offset-2 outline-accent-300 outline-accent-alpha-50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200"
                                @click="clearComments()">
                                <FontAwesome.Trash class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ $t("actions.clearComments") }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root>
                </HStack>

                <AppMenu.Root>
                    <AppMenu.Activator>
                        <Button>
                            <FontAwesome.Ellipsis class="h-4 fill-white" />
                        </Button>
                    </AppMenu.Activator>

                    <AppMenu.Content position-area="bottom span-right">
                        <AppMenu.Item @click="openSettings()">{{ $t("general.settings") }}</AppMenu.Item>
                        <!-- <AppMenu.Item>{{ $t("menu.main.templates") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.dummyCommenter") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.dictionary") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.integration") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.interaction") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.setlist") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.poll") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.backup") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.remoteView") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.timestamps") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.commentLog") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.plugins") }}</AppMenu.Item> -->
                        <AppMenu.Separator />
                        <AppMenu.Item @click="openFolder()">{{ $t("menu.main.openFolder") }}</AppMenu.Item>
                        <!-- <AppMenu.Item>{{ $t("menu.main.notice") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.support") }}</AppMenu.Item> -->

                        <AppMenu.Sub>
                            <AppMenu.SubActivator>{{ $t("general.others") }}</AppMenu.SubActivator>

                            <AppMenu.SubContent position-area="left span-bottom">
                                <AppMenu.Item @click="aboutDialogOpen = true">{{ $t("menu.main.others.about") }}</AppMenu.Item>
                                <AppMenu.Item @click="openDebugLogs()">{{ $t("menu.main.others.debugLogs") }}</AppMenu.Item>
                            </AppMenu.SubContent>
                        </AppMenu.Sub>
                    </AppMenu.Content>
                </AppMenu.Root>
            </template>
        </TitleBar>

        <AppAlertDialog.Root v-model="aboutDialogOpen">
            <AppAlertDialog.Content>
                <AppAlertDialog.SubContent>
                    <AppAlertDialog.Title>{{ $t("menu.main.others.about") }}</AppAlertDialog.Title>
                    <AppAlertDialog.Description>
                        <HStack alignment="top" :spacing="3" class="text-sm min-w-[33vw]">
                            <VStack class="border-accent-500 border-accent-alpha-30" alignment="leading" :spacing="1">
                                <span>前端版本</span>
                                <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-accent-subtle-bg-2">{{ productVersion() }}</span>
                            </VStack>
                            <VStack class="border-accent-500 border-accent-alpha-30" alignment="leading" :spacing="1">
                                <span>後端版本</span>
                                <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-accent-subtle-bg-2">{{ backendVersion }}</span>
                            </VStack>
                            <VStack class="border-accent-500 border-accent-alpha-30" alignment="leading" :spacing="1">
                                <span>後端種類</span>
                                <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-accent-subtle-bg-2">{{ Backend.name }}</span>
                            </VStack>
                        </HStack>
                    </AppAlertDialog.Description>
                </AppAlertDialog.SubContent>
                <AppAlertDialog.Close />
            </AppAlertDialog.Content>
        </AppAlertDialog.Root>

        <VStack alignment="leading" grow class="shrink! min-h-0 min-w-0 max-w-screen">
            <AppSplitter.Root class="p-1" orientation="vertical">
                <AppSplitter.Panel :default-size="28" :min-size="10">
                    <ServiceList :services="ConfigStore.config(c => c.services) ?? []" />
                </AppSplitter.Panel>

                <AppSplitter.Handle />

                <AppSplitter.Panel :default-size="50" :min-size="10">

                    <AppSplitter.Root class="h-full" orientation="horizontal">
                        <AppSplitter.Panel :default-size="50" :min-size="30">
                            <NamedPanel :heading="$t('events.heading') + ` (${$n(commentsCount)})`">
                                <EventsView :items="allEvents" />
                            </NamedPanel>
                        </AppSplitter.Panel>
                        
                        <AppSplitter.Handle />

                        <AppSplitter.Panel :default-size="50" :min-size="30">
                            <NamedPanel :heading="$t('services.gifts.heading')">
                                <AppSplitter.Root class="h-full mr-2" orientation="horizontal">
                                    <AppSplitter.Panel :default-size="50" :min-size="20">
                                        <div class="flex flex-row min-w-0 max-h-full h-full">
                                            <div class="flex grow overflow-x-hidden overflow-y-auto overscroll-contain min-w-0 min-h-0 h-full">
                                                <EventsView :items="giftEvents" />
                                            </div>
                                        </div>
                                    </AppSplitter.Panel>
                                    <AppSplitter.Handle />
                                    <AppSplitter.Panel :default-size="50" :min-size="20">
                                        <div class="flex flex-row min-w-0 max-h-full h-full">
                                            <div class="flex grow overflow-x-hidden overflow-y-auto overscroll-contain min-w-0 min-h-0 h-full">
                                                <EventsView :items="redemptionsEvents" />
                                            </div>
                                        </div>
                                    </AppSplitter.Panel>
                                </AppSplitter.Root>
                            </NamedPanel>
                        </AppSplitter.Panel>
                    </AppSplitter.Root>

                </AppSplitter.Panel>
                
                <AppSplitter.Handle />

                <AppSplitter.Panel :default-size="20" :min-size="10">
                    <VStack alignment="leading" grow class="w-full h-full max-w-full max-h-full">
                        <HStack alignment="top" grow class="shrink! self-stretch overflow-y-hidden min-h-0">
                            <HStack alignment="top" class="shrink! self-stretch max-h-full min-h-0">
                                <StreamList />
                            </HStack>
                        </HStack>
                    </VStack>
                </AppSplitter.Panel>
            </AppSplitter.Root>
         
        </VStack>
    </VStack>
</template>