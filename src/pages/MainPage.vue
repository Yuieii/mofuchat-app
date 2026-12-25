<script setup lang="ts">
import { IS_DEV, PRODUCT_NAME, productVersion, releaseVersion } from "@/constants.ts";
import { ConfigStore, startImportFromOneComme, useConfig } from "@/stores/config.ts";
import { Log } from "@/logging";
import { Backend, Commands } from "@/backend";
import { EventStore, MofuComment, MofuEvent, useMofuAppEvents, useMofuServiceEvents } from "@/stores/events/index.ts";

import { computed, markRaw, onMounted, Raw, ref } from "vue";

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

import MofuChatIcon from "@/assets/mofuchat.svg?component";
import MofuChatBrand from "@/components/ui/MofuChatBrand.vue";
import Badge from "@/components/ui/widgets/Badge.vue";
import LinkText from "@/components/ui/widgets/LinkText.vue";
import Spacer from "@/components/ui/view/Spacer.vue";
import IndevNotice from "@/components/ui/widgets/IndevNotice.vue";
import { UpdateCheckResult } from "@/backend/common";
import ContainerFrame from "@/components/ContainerFrame.vue";
import App from "./App.vue";
import Callout from "@/components/ui/widgets/Callout.vue";
import CommonInputContainer from "@/components/ui/widgets/CommonInputContainer.vue";
import { Utils } from "@/utils.ts";
import ChangelogRenderer from "@/components/markdown/ChangelogRenderer.vue";
import CollapsedPanel from "@/components/ui/CollapsedPanel.vue";
import DevModeBadge from "@/components/ui/widgets/DevModeBadge.vue";
import { useToasts } from "@/toast.ts";
import { useDevMode } from "@/composables/config.ts";

const { devMode } = useDevMode();
const { testComment } = useMofuServiceEvents();
const { notifyPill, notifyCard } = useToasts();
const { eventBus } = useMofuAppEvents();

eventBus.on("commentCleared", data => { 
    EventStore.cleanupEvents();
});

eventBus.on("commentDeleted", data => { 
    const index = EventStore.events.findIndex(c => c.event === "commentCreated" && c.data.data.id === data.id);
    if (index < 0) return;
    EventStore.events.splice(index, 1);
});

eventBus.on("closeRequested", data => {
    closeAppDialogOpen.value = true;
});

const { loaded } = useConfig();

(async () => { 
    await loaded;
    
    const comments = await Commands.fetchCommentsFromMemory();
    
    function createEvent(e: MofuEvent & { key: string }) {
        console.log(e);
        return e
    };

    EventStore.events.splice(0, EventStore.events.length, ...comments.map(c => createEvent({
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

async function skipImport() {
    let mofu = ConfigStore.config(c => c.config.ui);
    if (!mofu) return;

    mofu.shownLanding = true;
    await ConfigStore.saveConfig();

    landingStep2DialogOpen.value = true;
}

async function importFromOneComme() {
    let services = ConfigStore.config(c => c.services);
    if (!services) return;

    const logger = Log.createLogger("Importer");
    logger.log("Importing settings from OneComme...");

    landingImportInProgressDialogOpen.value = true;

    await startImportFromOneComme();

    landingImportInProgressDialogOpen.value = false;
    landingStep2DialogOpen.value = true;

    logger.log("Import completed");
}

async function openDonate() {
    await Backend.openUrl("https://www.hivebee.com.tw/yuieii/Donate");
}

async function openFolder() {
    const dir = await Backend.path.appDataDir();
    await Backend.openPath(dir);
}

async function createNewService() {
    await Commands.createService();
    await ConfigStore.loadConfig();
}

function clearComments() {
    Commands.clearComments();
}

function clearCommentsLog() {
    Commands.clearCommentsLog();
}

function clearCommentsConfirm(event: PointerEvent) {
    if (event.getModifierState("Shift")) {
        clearComments();
    } else {
        clearCommentsDialogOpen.value = true;
    }
}

function stopSpeech() {
    speechSynthesis.cancel();
}

const backendVersion = ref("...");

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

const landingDialogOpen = ref(false);
const landingSkipDialogOpen = ref(false);
const landingImportDialogOpen = ref(false);
const landingImportInProgressDialogOpen = ref(false);
const landingStep2DialogOpen = ref(false);
const landingHintPage = ref(0);
const closeAppDialogOpen = ref(false);

const serverPort = ref(0);
const portErrorDialogOpen = ref(false);

const clearCommentsDialogOpen = ref(false);
const clearCommentsLogDialogOpen = ref(false);

const updateDialogOpen = ref(false);
const updateDownloadDialogOpen = ref(false);
const updateInstallDialogOpen = ref(false);
const updateErrorDialogOpen = ref(false);
const updateCheckResult = ref<Raw<UpdateCheckResult> | null>(null);
const updateProgress = ref(0);
const updateProgressTotal = ref(0);

const testCommentJsonDialogOpen = ref(false);
const testCommentJsonContent = ref("{}");

function testCommentJson() {
    testCommentJsonDialogOpen.value = true;
}

function sendTestCommentJson() {
    try {
        const comment: MofuComment = JSON.parse(testCommentJsonContent.value);
        testComment(comment);
        notifyPill("已新增測試留言", {
            id: "frontend-debug-test-comment-json-success",
            variant: "success"
        });
    } catch (err) {
        notifyCard("無法新增測試留言", `${err}`, {
            id: "frontend-debug-test-comment-json-err",
            variant: "error"
        });
    }
}

async function startUpdate() {
    const update = updateCheckResult.value;
    if (update === null) return;

    updateDownloadDialogOpen.value = true;

    try {
        await Backend.downloadUpdate(update, event => {
            switch (event.event) {
                case "started":
                    updateProgressTotal.value = event.data.contentLength;
                    break;
                case "progress":
                    updateProgress.value += event.data.chunkLength;
                    break;
            }
        });

        updateDownloadDialogOpen.value = false;
        updateInstallDialogOpen.value = true;

        await Backend.installUpdate(update);
        await Backend.relaunch();
    } catch (err) {
        console.error(err);
        Backend.logger.error("Updater", `${err}`);

        updateDownloadDialogOpen.value = false;
        updateInstallDialogOpen.value = false;
        updateErrorDialogOpen.value = true;
    }
}

function getSize(bytes: number): string {
    const units = ["B", "KB", "MB", "GB", "TB"];
    let num = bytes;
    let unitIndex = 0;
    while (num >= 1024) {
        num /= 1024;
        unitIndex++;
    }

    const format = new Intl.NumberFormat("en");
    return `${format.format(num)} ${units[unitIndex]}`;
}

function getUpdateProgressPercent(): number {
    if (updateProgressTotal.value === 0) return 0;
    return updateProgress.value / updateProgressTotal.value;
}

async function runCheckUpdate() {
    try {
        const update = await Backend.checkUpdate();
        const raw = update ? markRaw(update) : null;
        updateCheckResult.value = raw;
        return update;
    } catch {
        updateCheckResult.value = null;
        return null;
    }
}

let checkUpdateInterval: number | undefined = undefined;

// async function runAutoUpdate() {
//     const update = await runCheckUpdate();
//     if (!update) return;

//     await startUpdate();
// }

function parseMarkdown(update: UpdateCheckResult) {
    return Utils.parseMarkdown(`\`\`\`md mofu-release
# v${update.version}
${update.body ?? ""}
\`\`\``);
}

onMounted(async () => {
    try {
        backendVersion.value = "v" + await Commands.getVersion();

        const landing = ConfigStore.config(c => c.config.ui.shownLanding) ?? false;
        if (!landing) {
            landingDialogOpen.value = true;
        }

        const port = (await Commands.getOneCommePort()) ?? 0;
        serverPort.value = port;

        if (port !== 0 && port !== 11180) {
            portErrorDialogOpen.value = true;
        }

        await runCheckUpdate();

        clearInterval(checkUpdateInterval);
        // @ts-ignore
        checkUpdateInterval ??= (() => {
            return setInterval(async () => {
                runCheckUpdate();
            }, 60000);
        })();
    } finally {
        await Commands.selfWindowAppear();
    }
});
</script>

<style lang="scss" scoped>
.tab-content-enter-from, .tab-content-leave-to {
    opacity: 0;
    order: 2;
}
.tab-content-enter-from {
    transform: translateY(30px);
}
.tab-content-leave-to {
    z-index: -10;
    filter: blur(5px);
    transform: scale(0.95);
}
.tab-content-enter-to, .tab-content-leave-from {
    opacity: 1;
    order: 1;
    transform: none;
}
.tab-content-move, .tab-content-enter-active, .tab-content-leave-active {
    transition-property: opacity, transform, filter;
    transition-duration: 0.15s, 0.5s, 1s;
    transition-timing-function: cubic-bezier(.06,.83,.42,.99);
}
.tab-content-leave-active {
    position: absolute;
    width: 100%;
}
</style>

<template>
    <!-- MARK: - Title bar -->
    <TitleBar>
        <template #title>
            <HStack alignment="center" :spacing="3">
                <FontAwesome.RoadBarrier v-if="IS_DEV" class="w-6" />
                <MofuChatBrand class="fill-titlebar-text-main text-titlebar-text-main" />
                <FontAwesome.RoadBarrier v-if="IS_DEV" class="w-6" />
            </HStack>
        </template>

        <template #left>
            <HStack alignment="center" class="divide-x-1 bg-titlebar-button-bg *:border-subtle-border-2 text-titlebar-text leading-[1] rounded-full text-sm outline-none">
                <AppTooltip.Root class="group" position-area="bottom">
                    <AppTooltip.Activator>
                        <button
                            class="focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-titlebar-button-hover-bg enabled:active:bg-titlebar-button-active-bg transition duration-200"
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
            <HStack v-if="updateCheckResult != null" alignment="center" class="divide-x-1 bg-accent-500 text-white fill-white leading-[1] rounded-full text-sm outline-none">
                <AppTooltip.Root class="group border-accent-400" position-area="bottom">
                    <AppTooltip.Activator>
                        <button 
                            class="focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] bg-green-600 disabled:opacity-50 enabled:hover:bg-green-400 enabled:active:bg-green-600 transition duration-200"
                            @click="updateDialogOpen = true">
                            <FontAwesome.CircleArrowUp class="h-4" />
                        </button>
                    </AppTooltip.Activator>
                    <AppTooltip.Content>
                        <span>有可用的更新</span>
                    </AppTooltip.Content>
                </AppTooltip.Root>
            </HStack>

            <HStack alignment="center" class="divide-x-1 *:border-subtle-border-2 bg-titlebar-button-bg leading-[1] rounded-full text-sm outline-none">
                <!-- <AppTooltip.Root class="group" position-area="bottom">
                    <AppTooltip.Activator>
                        <button 
                            class="text-titlebar-text fill-titlebar-text focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-titlebar-button-hover-bg enabled:active:bg-titlebar-button-active-bg transition duration-200"
                            @click="triggerDebug()">
                            <FontAwesome.Poo class="h-4" />
                        </button>
                    </AppTooltip.Activator>
                    <AppTooltip.Content>
                        <span>神秘測試按鈕</span>
                    </AppTooltip.Content>
                </AppTooltip.Root> -->
                <!-- <AppTooltip.Root class="group" position-area="bottom">
                    <AppTooltip.Activator>
                        <button class="text-titlebar-text fill-titlebar-text focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-titlebar-button-hover-bg enabled:active:bg-titlebar-button-active-bg transition duration-200">
                            <FontAwesome.AddressBook class="h-4" />
                        </button>
                    </AppTooltip.Activator>
                    <AppTooltip.Content>
                        <span>{{ $t("actions.viewersList") }}</span>
                    </AppTooltip.Content>
                </AppTooltip.Root> -->
                <AppTooltip.Root class="group" position-area="bottom">
                    <AppTooltip.Activator>
                        <button 
                            class="text-titlebar-text fill-titlebar-text focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-titlebar-button-hover-bg enabled:active:bg-titlebar-button-active-bg transition duration-200"
                            @click="stopSpeech()">
                            <FontAwesome.CircleStop class="h-4" />
                        </button>
                    </AppTooltip.Activator>
                    <AppTooltip.Content>
                        <span>{{ $t("actions.stopSpeech") }}</span>
                    </AppTooltip.Content>
                </AppTooltip.Root>
                <AppTooltip.Root class="group" position-area="bottom">
                    <AppTooltip.Activator>
                        <button 
                            class="text-titlebar-text fill-titlebar-text focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-titlebar-button-hover-bg enabled:active:bg-titlebar-button-active-bg transition duration-200"
                            @click="ev => clearCommentsConfirm(ev)">
                            <FontAwesome.Trash class="h-4" />
                        </button>
                    </AppTooltip.Activator>
                    <AppTooltip.Content>
                        <span>{{ $t("actions.clearComments") }}</span>
                    </AppTooltip.Content>
                </AppTooltip.Root>
            </HStack>

            <!-- MARK: Main menu -->
            <HStack alignment="center" class="overflow-clip bg-titlebar-button-bg leading-[1] rounded-full text-sm outline-none">
                <AppMenu.Root class="group">
                    <AppMenu.Activator>
                        <button class="focus:outline-2 outline-offset-2 outline-accent-300/50 group-first:rounded-l-full group-last:rounded-r-full px-[0.9em] py-[0.4em] disabled:opacity-50 enabled:hover:bg-titlebar-button-hover-bg enabled:active:bg-titlebar-button-active-bg transition duration-200">
                            <FontAwesome.Ellipsis class="h-4" />
                        </button>
                    </AppMenu.Activator>

                    <AppMenu.Content position-area="bottom span-right">
                        <AppMenu.Item @click="openSettings()">
                            <HStack alignment="center" :spacing="1">
                                <FontAwesome.Gear class="size-4" />
                                <span>{{ $t("general.settings") }}</span>
                            </HStack>
                        </AppMenu.Item>
                        <!-- <AppMenu.Item>{{ $t("menu.main.templates") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.dummyCommenter") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.dictionary") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.integration") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.interaction") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.setlist") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.poll") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.backup") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.remoteView") }}</AppMenu.Item>
                        <AppMenu.Item>{{ $t("menu.main.timestamps") }}</AppMenu.Item> -->

                        <AppMenu.Sub>
                            <AppMenu.SubActivator>
                                <HStack alignment="center" :spacing="1">
                                    <FontAwesome.RectangleList class="size-4" />
                                    <span>{{ $t("menu.main.commentLog") }}</span>
                                </HStack>
                            </AppMenu.SubActivator>
                            <AppMenu.SubContent position-area="left span-bottom">
                                <AppMenu.Item @click="Commands.openCommentsLogSearchWindow()">{{ $t("menu.commentLog.search") }}</AppMenu.Item>
                                <AppMenu.Separator />
                                <AppMenu.Item item-style="destructive" @click="clearCommentsLogDialogOpen = true">{{ $t("menu.commentLog.cleanup") }}</AppMenu.Item>
                            </AppMenu.SubContent>
                        </AppMenu.Sub>
                        <!-- <AppMenu.Item>{{ $t("menu.main.plugins") }}</AppMenu.Item> -->
                        <AppMenu.Separator />
                        <AppMenu.Item @click="openDonate()">
                            <VStack>
                                <HStack alignment="center" :spacing="1">
                                    <FontAwesome.MugSaucer class="size-4" />
                                    <span>贊助支持</span>
                                </HStack>
                                <HStack alignment="center" :spacing="1">
                                    <FontAwesome.MugSaucer class="size-4 opacity-0" />
                                    <span class="text-xs opacity-70">請悠依喝一杯咖啡！</span>
                                </HStack>
                            </VStack>
                        </AppMenu.Item>
                        <AppMenu.Separator />
                        <AppMenu.Item @click="openFolder()">{{ $t("menu.main.openFolder") }}</AppMenu.Item>
                        <AppMenu.Item @click="Commands.openChangelogsWindow()">{{ $t("menu.main.changelogs") }}</AppMenu.Item>
                        <!-- <AppMenu.Item>{{ $t("menu.main.support") }}</AppMenu.Item> -->

                        <AppMenu.Sub>
                            <AppMenu.SubActivator>{{ $t("general.others") }}</AppMenu.SubActivator>

                            <AppMenu.SubContent position-area="left span-bottom">
                                <AppMenu.Item @click="aboutDialogOpen = true">{{ $t("menu.main.others.about") }}</AppMenu.Item>
                                <AppMenu.Item @click="openDebugLogs()">{{ $t("menu.main.others.debugLogs") }}</AppMenu.Item>
                            </AppMenu.SubContent>
                        </AppMenu.Sub>
                    </AppMenu.Content>
                </AppMenu.Root>
            </HStack>
        </template>
    </TitleBar>

    <!-- MARK: - Dialogs -->

    <AppAlertDialog.Root v-if="updateCheckResult !== null" v-model="updateDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.update.available") }}</p>
                    <I18nT tag="p" keypath="dialogs.update.currentVersion">
                        <code class="text-sm px-2 py-0.5 bg-subtle-bg-3 rounded-md">{{ releaseVersion() }}</code>
                    </I18nT>
                    <I18nT tag="p" keypath="dialogs.update.newVersion">
                        <code class="text-sm px-2 py-0.5 bg-subtle-bg-3 rounded-md">v{{ updateCheckResult.version }}</code>
                    </I18nT>

                    <CollapsedPanel v-if="updateCheckResult.body" label="更新說明" class="mt-2 mofu-updater-panel">
                        <VStack class="max-h-[40vh] overflow-y-auto">
                            <ChangelogRenderer :root="parseMarkdown(updateCheckResult)" />
                        </VStack>
                    </CollapsedPanel>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="startUpdate()">{{ $t("dialogs.update.start") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-if="updateCheckResult !== null" v-model="updateDownloadDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <VStack :spacing="1">
                        <VStack>
                            <p>{{ $t("dialogs.update.downloading") }}</p>
                            <HStack class="text-sm opacity-50">
                                <span>
                                    {{ getSize(updateProgress) }} / {{ getSize(updateProgressTotal) }}
                                </span>
                                <Spacer />
                                <span>
                                    {{ Math.round(getUpdateProgressPercent() * 100) }}%
                                </span>
                            </HStack>
                        </VStack>
                        <div class="my-1 relative w-full h-1 rounded-full bg-accent-500/30">
                            <div class="h-full transition bg-accent-500 rounded-full" :style="{ width: (getUpdateProgressPercent() * 100) + '%' }"></div>
                        </div>
                    </VStack>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-if="updateCheckResult !== null" v-model="updateInstallDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="min-w-auto">
                    <HStack alignment="center" :spacing="2">
                        <FontAwesome.CircleNotch class="w-8 animate-spin" />
                        <p>{{ $t("dialogs.update.installing") }}</p>
                    </HStack>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="updateErrorDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>下載安裝更新的過程中發生錯誤。</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="closeAppDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>您確定要關閉嗎？</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>返回</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="Commands.shutdown()">關閉</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.landing.welcome", [PRODUCT_NAME]) }}</p>
                    <p>{{ $t("dialogs.landing.firstTimeImportPromptLine1") }}</p>
                    <p>{{ $t("dialogs.landing.firstTimeImportPromptLine2") }}</p>
                    <IndevNotice />
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel @click="landingSkipDialogOpen = true">{{ $t("general.actions.skip") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="landingImportDialogOpen = true">{{ $t("dialogs.landing.import") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingSkipDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.landing.skipImportMessageLine1", [PRODUCT_NAME]) }}</p>
                    <p>{{ $t("dialogs.landing.skipImportMessageLine2", [PRODUCT_NAME]) }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel @click="landingDialogOpen = true">{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="skipImport()">{{ $t("general.actions.skip") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingImportDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.importOneCommeConfig.line1", [PRODUCT_NAME]) }}</p>
                    <p>{{ $t("dialogs.importOneCommeConfig.line2", [PRODUCT_NAME]) }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel @click="landingDialogOpen = true">{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="importFromOneComme()">{{ $t("dialogs.landing.import") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingImportInProgressDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <HStack alignment="center" :spacing="2">
                        <FontAwesome.CircleNotch class="w-9 animate-spin" />
                        <p>{{ $t("dialogs.importOneCommeConfig.inProgress") }}</p>
                    </HStack>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingStep2DialogOpen">
        <AppAlertDialog.Content class="overflow-clip">
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="relative">
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.postLanding.completed") }}</p>

                    <HStack :spacing="4" class="mt-3 min-w-0">
                        <VStack class="bg-app-subtext-muted w-1 rounded-full"></VStack>
                        <VStack alignment="leading" class="shrink!">
                            <Badge>{{ landingHintPage + 1 }} ／ 3</Badge>
                            <TransitionGroup name="tab-content">
                                <VStack v-if="landingHintPage === 0" alignment="leading" class="shrink!">
                                    <div class="mt-1">
                                        <p>{{ $t("dialogs.postLanding.page1.line1", [PRODUCT_NAME]) }}</p>
                                        <p>{{ $t("dialogs.postLanding.page1.line2", [PRODUCT_NAME]) }}</p>
                                        <p>{{ $t("dialogs.postLanding.page1.line3", [PRODUCT_NAME]) }}</p>
                                    </div>
                                    <div class="mt-1 opacity-50 text-sm">
                                        <ol class="list-decimal ml-5">
                                            <li>{{ $t("dialogs.postLanding.page1.hint1", [PRODUCT_NAME]) }}</li>
                                            <li>{{ $t("dialogs.postLanding.page1.hint2", [PRODUCT_NAME]) }}</li>
                                        </ol>
                                    </div>
                                </VStack>
                                <VStack v-if="landingHintPage === 1" alignment="leading" class="shrink!">
                                    <div class="mt-1">
                                        <p>{{ $t("dialogs.postLanding.page2.line1", [PRODUCT_NAME]) }}</p>
                                        <i18n-t tag="p" keypath="dialogs.postLanding.page2.line2">
                                            <span>{{ PRODUCT_NAME }}</span>
                                            <code class="bg-subtle-bg-3 px-1 py-0.5 rounded-md select-text">templates</code>
                                        </i18n-t>
                                        <p>{{ $t("dialogs.postLanding.page2.line3", [PRODUCT_NAME]) }}</p>
                                    </div>
                                    <div class="mt-1 opacity-50 text-sm">
                                        <ol class="list-decimal ml-5">
                                            <li>{{ $t("dialogs.postLanding.page2.hint1", [PRODUCT_NAME]) }}</li>
                                        </ol>
                                    </div>
                                </VStack>
                                <VStack v-if="landingHintPage === 2" alignment="leading" class="shrink!">
                                    <div class="mt-1">
                                        <IndevNotice />
                                    </div>
                                    <div class="mt-1 opacity-50 text-sm">
                                        <ol class="list-decimal ml-5">
                                            <!-- Bug? Typing URL fails to compile -->
                                            <i18n-t tag="li" keypath="dialogs.postLanding.page3.hint1">
                                                <span>{{ PRODUCT_NAME }}</span>
                                                <LinkText :href="'https:/' + '/github.com/Yuieii/mofuchat-app'">GitHub</LinkText>
                                            </i18n-t>
                                        </ol>
                                    </div>
                                </VStack>
                            </TransitionGroup>
                        </VStack>
                    </HStack>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel :disabled="landingHintPage === 0" @click="landingStep2DialogOpen = true; landingHintPage = Math.max(0, landingHintPage - 1)">{{ $t("general.actions.prevPage") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Cancel v-if="landingHintPage < 2" @click="landingStep2DialogOpen = true; landingHintPage++">{{ $t("general.actions.nextPage") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Cancel v-if="landingHintPage >= 2">{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="aboutDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <VStack alignment="leading" class="pb-1">
                        <MofuChatBrand class="pb-3 pt-1" />
                    </VStack>

                    <HStack alignment="top" :spacing="4" class="text-sm min-w-[33vw]">
                        <VStack alignment="leading" :spacing="1">
                            <span>前端版本</span>
                            <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-subtle-bg-3">{{ productVersion() }}</span>
                        </VStack>
                        <VStack alignment="leading" :spacing="1">
                            <span>後端版本</span>
                            <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-subtle-bg-3">{{ backendVersion }}</span>
                        </VStack>
                        <VStack alignment="leading" :spacing="1">
                            <span>後端種類</span>
                            <span class="select-text leading-[1] inline-flex font-mono rounded-lg px-2 py-1 bg-subtle-bg-3">{{ Backend.name }}</span>
                        </VStack>
                    </HStack>

                    <VStack class="mt-3 border-accent-500/30 text-sm" alignment="leading" :spacing="1">
                        <span>模板伺服器</span>

                        <CommonInputContainer class="w-full opacity-50">
                            <input class="px-3 py-1.5" disabled :value="`http://localhost:${serverPort}/templates/`">
                        </CommonInputContainer>
                    </VStack>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.Close />
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="clearCommentsDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <VStack :spacing="1">
                        <p>您確定要清除留言嗎？</p>
                        <Callout class="text-xs">
                            {{ $t("dialogs.confirms.skipHint") }}
                        </Callout>
                    </VStack> 
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="clearComments()">{{ $t("general.actions.clear") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="clearCommentsLogDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <VStack :spacing="1">
                        <p>您確定要清理「留言記錄」嗎？</p>
                        <p>您無法反悔這個操作。</p>
                    </VStack> 
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="clearCommentsLog()">清除</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="portErrorDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>本次啟動的模板伺服器 Port 並非 11180。</p>
                    <p>因有其他程式占用，本次啟動已改為使用 {{ serverPort }}。</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>
    
    <AppAlertDialog.Root v-model="testCommentJsonDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description>
                    <MofuChatBrand class="pb-3 pt-1" />
                    <VStack :spacing="2">
                        <HStack alignment="center" :spacing="2">
                            <span>測試留言 JSON</span>
                            <DevModeBadge />
                        </HStack>
                        <CommonInputContainer class="min-w-[40vw]">
                            <textarea class="px-3 py-2 font-mono" v-model="testCommentJsonContent">dd</textarea>
                        </CommonInputContainer>
                    </VStack>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Action @click="sendTestCommentJson()">{{ $t("general.actions.ok") }}</AppAlertDialog.Action>
                <AppAlertDialog.Close />
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <!-- MARK: - Main UI -->

    <VStack alignment="leading" grow class="shrink! min-h-0 min-w-0 max-w-screen">
        <AppSplitter.Root class="p-1" orientation="vertical">
            <AppSplitter.Panel :default-size="28" :min-size="10">
                <ServiceList :services="ConfigStore.config(c => c.services) ?? []" />
            </AppSplitter.Panel>

            <AppSplitter.Handle />

            <AppSplitter.Panel :default-size="50" :min-size="10">

                <AppSplitter.Root class="h-full" orientation="horizontal">
                    <AppSplitter.Panel :default-size="50" :min-size="20">
                        <NamedPanel :heading="$t('events.heading') + ` (${$n(commentsCount)})`">
                            <EventsView :items="allEvents" :can-delete-comment="true" />

                            <template #toolbar>
                                <HStack>
                                    <AppTooltip.Root v-if="devMode">
                                        <AppTooltip.Activator>
                                            <button 
                                                class="cursor-pointer transition hover:bg-titlebar-button-hover-bg px-3 py-2"
                                                @click="testCommentJson()">
                                                <FontAwesome.Code class="size-4" />
                                            </button>
                                        </AppTooltip.Activator>
                                        <AppTooltip.Content>
                                            <span>測試留言 (JSON)</span>
                                        </AppTooltip.Content>
                                    </AppTooltip.Root>
                                </HStack>
                            </template>
                        </NamedPanel>
                    </AppSplitter.Panel>
                    
                    <AppSplitter.Handle />

                    <AppSplitter.Panel :default-size="50" :min-size="15">
                        <NamedPanel :heading="$t('services.gifts.heading')">
                            <AppSplitter.Root class="h-full mr-2" orientation="horizontal">
                                <AppSplitter.Panel :default-size="50" :min-size="20">
                                    <div class="flex flex-row min-w-0 max-h-full h-full">
                                        <div class="flex grow overflow-x-hidden overflow-y-auto overscroll-contain min-w-0 min-h-0 h-full">
                                            <EventsView :items="giftEvents" :can-delete-comment="true" />
                                        </div>
                                    </div>
                                </AppSplitter.Panel>
                                <AppSplitter.Handle />
                                <AppSplitter.Panel :default-size="50" :min-size="20">
                                    <div class="flex flex-row min-w-0 max-h-full h-full">
                                        <div class="flex grow overflow-x-hidden overflow-y-auto overscroll-contain min-w-0 min-h-0 h-full">
                                            <EventsView :items="redemptionsEvents" :can-delete-comment="true" />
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
</template>