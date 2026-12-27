<script setup lang="ts">
import { Commands } from '@/backend';
import { AppAlertDialog } from '@/components/ui/dialog';
import { FontAwesome } from '@/components/ui/icons';
import MofuChatBrand from '@/components/ui/MofuChatBrand.vue';
import { AppSelect } from '@/components/ui/select';
import SettingsControl from '@/components/ui/settings/SettingsControl.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import HStack from '@/components/ui/view/HStack.vue';
import Spacer from '@/components/ui/view/Spacer.vue';
import VStack from '@/components/ui/view/VStack.vue';
import DevModeBadge from '@/components/ui/widgets/DevModeBadge.vue';
import ExperimentalBadge from '@/components/ui/widgets/ExperimentalBadge.vue';
import Switch from '@/components/ui/widgets/Switch.vue';
import { makeConfigRef } from '@/composables/config';
import { PRODUCT_NAME } from '@/constants';
import { ConfigStore, startImportFromOneComme } from '@/stores/config';
import { useToasts } from '@/toast';
import { ref, watch } from 'vue';

const languageConfig = makeConfigRef({
    getFromConfig(c) {
        return c.config.app.lang;
    },
    defaultValue() {
        return "?";
    }
});

const devModeConfig = makeConfigRef({
    getFromConfig(c) {
        return c.config.app.developerMode;
    },
    defaultValue() {
        return false;
    }
});

const devModeConfigDebounced = makeConfigRef({
    getFromConfig(c) {
        return c.config.app.developerMode;
    },
    defaultValue() {
        return false;
    },
    debounce: true,
});

watch(() => devModeConfig.value, (v, old) => { 
    if (!v) {
        brandClickCount.value = 0;
    }
});

const landingImportDialogOpen = ref(false);
const landingImportTemplatesDialogOpen = ref(false);
const landingImportCommentsDatabaseDialogOpen = ref(false);
const landingImportInProgressDialogOpen = ref(false);
const landingStep2DialogOpen = ref(false);
const importErrorDialogOpen = ref(false);
const importErrorMessage = ref("");

async function doImportDialogSequence(run: () => Promise<void>) {
    landingImportInProgressDialogOpen.value = true;

    try {
        await run();
        landingImportInProgressDialogOpen.value = false;
        landingStep2DialogOpen.value = true;
    } catch (ex) {
        landingImportInProgressDialogOpen.value = false;
        importErrorMessage.value = `${ex}`;
        importErrorDialogOpen.value = true;
    }
}

async function importFromOneComme() {
    let services = ConfigStore.config(c => c.services);
    if (!services) return;

    await doImportDialogSequence(async () => { 
        await startImportFromOneComme();
    });
}

async function importTemplatesFromOneComme() {
    await doImportDialogSequence(async () => { 
        await Commands.copyTemplates();
    });
}

async function importCommentsDatabaseFromOneComme() {
    await doImportDialogSequence(async () => { 
        await Commands.copyCommentsDatabase();
    });
}

const { notifyPill } = useToasts();
const brandClickCount = ref(0);

function brandClick() {
    brandClickCount.value++;

    const activateCount = 10;
    const threshold = 5;
    const count = brandClickCount.value;

    if (count >= threshold) {
        if (count < activateCount) {
            notifyPill(`再按 ${activateCount - count} 次即可啟用開發者模式`, {
                id: "pill-dev-mode"
            });
        }
        
        if (count >= activateCount) {
            devModeConfig.value = true;
            notifyPill(`已啟用開發者模式`, {
                id: "pill-dev-mode",
                variant: "success",
            });
        }
    }
}

</script>

<template>
    <SettingsGroup v-if="devModeConfig">
        <SettingsItem>
            <template #label>
                <span>{{ $t("settings.others.language") }}</span>
                <DevModeBadge />
            </template>

            <SettingsControl>
                <AppSelect.Root v-model="languageConfig" :mandatory="true" :multiple="false">
                    <AppSelect.Activator>
                        <AppSelect.Value v-slot="{ selectedValue }">
                                {{ `${$te("language.name", selectedValue as string) ? $t("language.name", 0, { locale: selectedValue as string }) : selectedValue as string}` }}
                        </AppSelect.Value>
                        <AppSelect.Placeholder />
                        <AppSelect.Cue />
                    </AppSelect.Activator>

                    <AppSelect.Content>
                        <template v-for="lang in $i18n.availableLocales" :key="lang">
                            <AppSelect.Item :value="lang" :lang="lang">
                                {{ `${$te("language.name", lang) ? $t("language.name", 0, { locale: lang }) : lang}` }}
                            </AppSelect.Item>
                        </template>
                    </AppSelect.Content>
                </AppSelect.Root>
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup v-if="devModeConfig">
        <template #label>
            <HStack :spacing="2">
                <span>開發者模式</span>
                <DevModeBadge />
            </HStack>
        </template>
        <SettingsItem label="啟用">
            <SettingsControl>
                <Switch v-model="devModeConfigDebounced" />
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>

    <VStack alignment="leading" class="px-1" :spacing="2">
        <button class="bg-[#f003] hover:bg-[#f005] text-red-800 dark:text-red-300 text-sm px-3 py-2 rounded-md transition cursor-pointer"
            @click="landingImportDialogOpen = true">{{ $t("settings.others.importOneCommeConfigs") }}</button>
        <button class="bg-[#f003] hover:bg-[#f005] text-red-800 dark:text-red-300 text-sm px-3 py-2 rounded-md transition cursor-pointer"
            @click="landingImportTemplatesDialogOpen = true">{{ $t("settings.others.importOneCommeTemplates") }}</button>
        <button class="bg-[#f003] hover:bg-[#f005] text-red-800 dark:text-red-300 text-sm px-3 py-2 rounded-md transition cursor-pointer"
            @click="landingImportCommentsDatabaseDialogOpen = true">{{ $t("settings.others.importOneCommeCommentLogs") }}</button>
    </VStack>

    <Spacer />

    <VStack alignment="center" class="p-5 opacity-50">
        <MofuChatBrand class="not-dark:fill-accent-500! not-dark:text-accent-500! cursor-pointer" @click="brandClick()" />
    </VStack>

    <AppAlertDialog.Root v-model="landingImportDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="px-2">
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.importOneCommeConfig.line1", [PRODUCT_NAME]) }}</p>
                    <p>{{ $t("dialogs.importOneCommeConfig.line2", [PRODUCT_NAME]) }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="importFromOneComme()">{{ $t("dialogs.landing.import") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingImportTemplatesDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="px-2">
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.importOneCommeTemplates.line1", [PRODUCT_NAME]) }}</p>
                    <p>{{ $t("dialogs.importOneCommeTemplates.line2", [PRODUCT_NAME]) }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="importTemplatesFromOneComme()">{{ $t("dialogs.landing.import") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingImportCommentsDatabaseDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="px-2">
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.importOneCommeCommentsDatabase.line1", [PRODUCT_NAME]) }}</p>
                    <p>{{ $t("dialogs.importOneCommeCommentsDatabase.line2", [PRODUCT_NAME]) }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.back") }}</AppAlertDialog.Cancel>
                <AppAlertDialog.Action @click="importCommentsDatabaseFromOneComme()">{{ $t("dialogs.landing.import") }}</AppAlertDialog.Action>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="landingImportInProgressDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="px-2">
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
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="px-2">
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.importOneCommeConfig.completed") }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>

    <AppAlertDialog.Root v-model="importErrorDialogOpen">
        <AppAlertDialog.Content>
            <AppAlertDialog.SubContent>
                <AppAlertDialog.Description class="px-2">
                    <MofuChatBrand class="pb-3 pt-1" />
                    <p>{{ $t("dialogs.importOneCommeConfig.errored") }}</p>
                    <p>{{ importErrorMessage }}</p>
                </AppAlertDialog.Description>
            </AppAlertDialog.SubContent>
            <AppAlertDialog.ActionBar>
                <AppAlertDialog.Cancel>{{ $t("general.actions.ok") }}</AppAlertDialog.Cancel>
            </AppAlertDialog.ActionBar>
        </AppAlertDialog.Content>
    </AppAlertDialog.Root>
</template>