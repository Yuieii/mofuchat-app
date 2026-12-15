<script setup lang="ts">
import CollapsedPanel from '@/components/ui/CollapsedPanel.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import VStack from '@/components/ui/view/VStack.vue';
import Switch from '@/components/ui/widgets/Switch.vue';
import { makeConfigRef } from '@/composables/config';
import { ref } from 'vue';

const twitchGetChannelPointMessage = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.twitch.getChannelPointMessage;
    },
    defaultValue() {
        return true;
    },
});

const twitchExportChannelPointMessage = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.twitch.exportChannelPointMessage;
    },
    defaultValue() {
        return true;
    },
});

const twitchSharedChatGetForeignComment = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.twitch.sharedChatGetForeignComment;
    },
    defaultValue() {
        return true;
    },
});

const twitchSharedChatExportForeignComment = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.twitch.sharedChatExportForeignComment;
    },
    defaultValue() {
        return true;
    },
});

const twitchSharedChatMarkForeignComment = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.twitch.sharedChatMarkForeignComment;
    },
    defaultValue() {
        return true;
    },
});

const twitchSharedChatSpeechForeignComment = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.twitch.sharedChatSpeechForeignComment;
    },
    defaultValue() {
        return true;
    }
});

const youtubeCutHandleAt = makeConfigRef({
    getFromConfig(c) {
        return c.config.platform.youtube.cutHandleAt;
    },
    defaultValue() {
        return true;
    }
});

</script>

<template>
    <CollapsedPanel label="Twitch" class="my-0">
        <VStack class="gap-5 p-3 text-sm">
            <SettingsGroup>
                <SettingsItem :label="$t('settings.site.twitch.getChannelPointMessage')">
                    <Switch class="mr-5" v-model="twitchGetChannelPointMessage" />
                </SettingsItem>
                <SettingsItem v-if="twitchGetChannelPointMessage" :label="$t('settings.site.twitch.exportChannelPointMessage')">
                    <Switch class="mr-5" v-model="twitchExportChannelPointMessage" />
                </SettingsItem>
            </SettingsGroup>

            <SettingsGroup>
                <SettingsItem :label="$t('settings.site.twitch.sharedChatGetForeignComment')">
                    <Switch class="mr-5" v-model="twitchSharedChatGetForeignComment" />
                </SettingsItem>
                <SettingsItem v-if="twitchSharedChatGetForeignComment" :label="$t('settings.site.twitch.sharedChatExportForeignComment')">
                    <Switch class="mr-5" v-model="twitchSharedChatExportForeignComment" />
                </SettingsItem>
                <SettingsItem v-if="twitchSharedChatGetForeignComment" :label="$t('settings.site.twitch.sharedChatMarkForeignComment')">
                    <Switch class="mr-5"  v-model="twitchSharedChatMarkForeignComment" />
                </SettingsItem>
                <SettingsItem v-if="twitchSharedChatGetForeignComment" :label="$t('settings.site.twitch.sharedChatSpeechForeignComment')">
                    <Switch class="mr-5" v-model="twitchSharedChatSpeechForeignComment" />
                </SettingsItem>
            </SettingsGroup>
        </VStack>
    </CollapsedPanel>
    
    <CollapsedPanel label="YouTube" class="my-0">
        <VStack class="gap-5 p-3 text-sm">
            <SettingsGroup>
                <SettingsItem :label="$t('settings.site.youtube.cutHandleAt')">
                    <Switch class="mr-5" v-model="youtubeCutHandleAt" />
                </SettingsItem>
            </SettingsGroup>
        </VStack>
    </CollapsedPanel>
</template>