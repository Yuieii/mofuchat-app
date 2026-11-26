<script setup lang="ts">
import "./assets/scss/style.scss";

import { path } from "@tauri-apps/api";
import { openPath } from "@tauri-apps/plugin-opener";

import { computed, onMounted, toRef } from "vue";
import ContainerDebug from "./components/ContainerDebug.vue";
import ServiceList from "./components/ServiceList.vue";
import StreamList from "./components/StreamList.vue";
import { AppSplitter } from "./components/ui/splitter/index.ts";

import { ConfigStore, useConfig } from "./stores/config.ts";
import EventsView from "./components/EventsView.vue";
import TitleBar from "./components/TitleBar.vue";
import { Log } from "./log.ts";
import { platform } from "@tauri-apps/plugin-os";
import Button from "./components/ui/widgets/Button.vue";
import { AppMenu } from "./components/ui/menu/index.ts";
import { FontAwesome } from "./components/ui/icons/index.ts";
import { AppTooltip } from "./components/ui/tooltip/index.ts";
import { invoke } from "@tauri-apps/api/core";
import { useTheme, useWindowStyling } from "./composables/index.ts";
import { PRODUCT_NAME, PRODUCT_VERSION } from "./constants.ts";
import { EventStore, MofuComment, MofuEvent, useMofuAppEvents, useMofuServiceEvents } from "./stores/events/index.ts";
import { Utils } from "./utils.ts";
import FallbackView from "./components/FallbackView.vue";
import NamedPanel from "./components/ui/NamedPanel.vue";
import { Commands } from "./commands.ts";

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
    
    const comments = await invoke<MofuComment[]>("fetch_comments_from_memory");
    
    function createEvent(e: MofuEvent & { key: string }) {
        return e
    };

    EventStore.events.splice(0, EventStore.events.length, ...comments.map(c => createEvent({
        event: "commentCreated",
        data: c,
        key: c.data.id
    })))
})();

const logger = Log.createLogger("App");

function openSettings() {
    Commands.openSettingsWindow();
}

function openDebugLogs() {
    Commands.openLogsWindow();
}

async function openFolder() {
    const dir = await path.appDataDir();
    await openPath(dir);
}

function createNewService() {
    // TODO: Leave this to backend?

    const services = ConfigStore.data?.services;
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

const { defaultBackground } = useWindowStyling();
const { isLight } = useTheme();

const accentStyle = computed(() => { 
    const config = ConfigStore.data?.config.mofu;
    if (!config) return {};

    return {
        "--mofu-accent-color-h": `${config.accentProfile.hue}deg`,
        "--mofu-accent-color-s": `${config.accentProfile.saturation}%`,
    }
});

const allEvents = computed(() => EventStore.events.toReversed());

const giftEvents = computed(() => allEvents.value
    .filter(e => e.event === "commentCreated" && e.data.data.hasGift));

const redemptionsEvents = computed(() => allEvents.value
    .filter(e => e.event === "commentCreated" && e.data.service === "twitch" && e.data.data.redemption));

</script>

<template>
    <div class="flex flex-col min-h-0 min-w-0 w-screen h-screen max-w-screen max-h-screen overscroll-none overflow-hidden" 
        :class="isLight ? `${defaultBackground} scheme-only-light` : `${defaultBackground} scheme-only-dark`"
        :style="accentStyle">
        <TitleBar :title="`${PRODUCT_NAME} ${PRODUCT_VERSION}`">
            <template #title>
                <span data-tauri-drag-region>{{ PRODUCT_NAME }}</span>&nbsp;
                <span data-tauri-drag-region class="text-xs opacity-50">{{ PRODUCT_VERSION }}</span>
            </template>

            <template #left>
                <div class="divide-x-1 shrink-0 bg-accent-500 text-white fill-white leading-[1] rounded-full text-sm outline-none overflow-hidden">
                    <AppTooltip.Root class="border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button
                                class="px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200"
                                @click="createNewService()">
                                <FontAwesome.Plus class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                          <AppTooltip.Content>
                              <span>{{ $t("general.actions.add") }}</span>
                          </AppTooltip.Content>
                    </AppTooltip.Root>
                </div>
                <!-- <Button @click="createNewService()">{{ $t("general.actions.add") }}</Button> -->
            </template>

            <template #right>
                <div class="divide-x-1 shrink-0 bg-accent-500 text-white fill-white leading-[1] rounded-full text-sm outline-none overflow-hidden">
                    <!-- <AppTooltip.Root class="border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button class="px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200">
                                <FontAwesome.AddressBook class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ $t("actions.viewersList") }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root>
                    <AppTooltip.Root class="border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button class="px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200">
                                <FontAwesome.CircleStop class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ $t("actions.stopSpeech") }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root> -->
                    <AppTooltip.Root class="border-accent-400" position-area="bottom">
                        <AppTooltip.Activator>
                            <button 
                                class="px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-accent-400 enabled:active:bg-accent-600 transition duration-200"
                                @click="clearComments()">
                                <FontAwesome.Trash class="h-4" />
                            </button>
                        </AppTooltip.Activator>
                        <AppTooltip.Content>
                            <span>{{ $t("actions.clearComments") }}</span>
                        </AppTooltip.Content>
                    </AppTooltip.Root>
                </div>

                <AppMenu.Root>
                    <AppMenu.Activator>
                        <Button>
                            <FontAwesome.Ellipsis class="h-4 fill-white" />
                        </Button>
                    </AppMenu.Activator>

                    <AppMenu.Content position-area="bottom">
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

                            <AppMenu.SubContent position-area="left">
                                <AppMenu.Item>{{ $t("menu.main.others.about") }}</AppMenu.Item>
                                <AppMenu.Item @click="openDebugLogs()">{{ $t("menu.main.others.debugLogs") }}</AppMenu.Item>
                            </AppMenu.SubContent>
                        </AppMenu.Sub>
                    </AppMenu.Content>
                </AppMenu.Root>
            </template>
        </TitleBar>

        <main class="flex flex-col grow min-h-0 min-w-0 max-w-screen">
            <div class="flex flex-row grow min-w-0 min-h-0">
                <div class="flex flex-col grow min-w-0 min-h-0">

                    <AppSplitter.Root class="p-1" orientation="vertical">
                        <AppSplitter.Panel :default-size="28" :min-size="10">
                            <ServiceList :services="ConfigStore.data?.services ?? []" />
                        </AppSplitter.Panel>

                        <AppSplitter.Handle />

                        <AppSplitter.Panel :default-size="50" :min-size="10">

                            <AppSplitter.Root class="h-full" orientation="horizontal">
                                <AppSplitter.Panel :default-size="50" :min-size="30">
                                    <NamedPanel :heading="$t('events.heading')">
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
                            <div class="flex flex-col w-full h-full max-w-full max-h-full">
                                <div class="hidden flex flex-row justify-between items-center shrink-0 rounded-t-lg bg-white backdrop-blur-xl z-1 border-b-1 border-b-[#0003]">
                                    <span class="text-accent-400 text-sm px-3 py-2">禮物/超級留言</span>
                                    <div class="text-accent-400 text-sm px-3 py-2">Tools</div>
                                </div>
                                <div class="grow flex flex-row overflow-y-hidden min-h-0">
                                    <div class="flex flex-row max-h-full min-h-0">
                                        <StreamList />
                                    </div>
                                </div>
                            </div>
                        </AppSplitter.Panel>
                    </AppSplitter.Root>
                </div>
            </div>
         
        </main>
    </div>
</template>