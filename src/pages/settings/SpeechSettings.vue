<script setup lang="ts">
import SpeechDictionaryList from '@/components/SpeechDictionaryList.vue';
import { AppSelect } from '@/components/ui/select';
import SettingsControl from '@/components/ui/settings/SettingsControl.vue';
import SettingsGroup from '@/components/ui/settings/SettingsGroup.vue';
import SettingsItem from '@/components/ui/settings/SettingsItem.vue';
import VStack from '@/components/ui/view/VStack.vue';
import CommonInputContainer from '@/components/ui/widgets/CommonInputContainer.vue';
import Slider from '@/components/ui/widgets/Slider.vue';
import Switch from '@/components/ui/widgets/Switch.vue';
import { makeConfigRef, makeDictRef } from '@/composables/config';
import { ConfigStore, SpeechDictionary } from '@/stores/config';
import { ref, watch, WatchHandle, WatchSource } from 'vue';

const voices = ref(speechSynthesis.getVoices());

const speechVoice = (() => {
    function defaultValue() {
        return voices.value.find(c => c.default);
    }

    return makeConfigRef({
        getFromConfig(c) {
            return c.config.speech.voice;
        },
        defaultValue() {
            return defaultValue();
        },
        deserialize(data) {
            return voices.value.find(c => c.name === data) ?? defaultValue();
        },
        serialize(data) {
            return data.name;
        },
    });
})();

// const speechVoice = ref(voices.value.filter(c => c.default)[0] ?? voices.value[0]);
const speechVolume = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.volume;
    },
    defaultValue() {
        return 1;
    },
    debounce: true,
});

const speechRate = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.rate;
    },
    defaultValue() {
        return 1;
    },
    debounce: true,
});

const speechPitch = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.pitch;
    },
    defaultValue() {
        return 1;
    },
    debounce: true,
});

const speechFormat = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.speechFormat;
    },
    defaultValue() {
        return "{comment}"
    },
    debounce: true,
});

const commentLengthLimit = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.commentLengthLimit;
    },
    defaultValue() {
        return true;
    },
});

const commentLength = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.commentLength;
    },
    defaultValue() {
        return 50;
    },
});

const nameLengthLimit = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.nameLengthLimit;
    },
    defaultValue() {
        return true;
    },
});

const nameLength = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.nameLength;
    },
    defaultValue() {
        return 10;
    },
});

const excludedUser = makeConfigRef({
    getFromConfig(c) {
        return c.config.speech.excludeUser;
    },
    defaultValue() {
        return "";
    },
});

const speechDict = makeDictRef({
    getFromConfig(container) {
        return container.dictionary;
    },
    defaultValue() {
        return [] as [from: string, to: string][];
    },
});

const initialized = ref(false);

function watchDict<S>(watcher: WatchSource<S>, cb: (data: SpeechDictionary, value: S) => void): WatchHandle {
    return watch(watcher, async value => { 
        if (!initialized.value) return;

        const data = ConfigStore.dict(d => d);
        if (!data) return;

        cb(data, value);
        await ConfigStore.saveConfig();
    }, {
        deep: true
    });
}

watchDict(() => speechDict.value, async (data, value) => {
    data.dictionary = value;
});

speechSynthesis.addEventListener("voiceschanged", _ => {
    voices.value = speechSynthesis.getVoices();

    const def = voices.value.find(c => c.default)!;

    const config = ConfigStore.config(c => c.config.speech);
    if (!config) return;

    speechVoice.value = voices.value.find(c => c.name === config.voice) ?? def;
});
</script>

<template>
    <SettingsGroup>
        <SettingsItem :label="$t('settings.speech.voice')">
            <SettingsControl>
                <AppSelect.Root v-model="speechVoice" :mandatory="true" :multiple="false">
                    <AppSelect.Activator>
                        <AppSelect.Value v-slot="{ selectedValue }">
                            {{ `(${(selectedValue as SpeechSynthesisVoice)?.lang}) ${(selectedValue as SpeechSynthesisVoice)?.name}` }}
                        </AppSelect.Value>
                        <AppSelect.Placeholder />
                        <AppSelect.Cue />
                    </AppSelect.Activator>

                    <AppSelect.Content>
                        <AppSelect.Item v-for="voice in voices" :key="voice.voiceURI" :value="voice">
                            {{ `(${voice.lang}) ${voice.name}` }}
                        </AppSelect.Item>
                    </AppSelect.Content>
                </AppSelect.Root>
            </SettingsControl>
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup>
        <SettingsItem :label="$t('settings.speech.volume')">
            <Slider :min="0" :max="1" :step="0.01" v-model="speechVolume" class="mr-5 w-full" />
        </SettingsItem>
        <SettingsItem :label="$t('settings.speech.rate')">
            <Slider :min="0" :max="10" :step="0.1" v-model="speechRate" class="mr-5 w-full" />
        </SettingsItem>
        <SettingsItem :label="$t('settings.speech.pitch')">
            <Slider :min="0" :max="2" :step="0.1" v-model="speechPitch" class="mr-5 w-full" />
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup>
        <SettingsItem :label="$t('settings.speech.commentLengthLimit')">
            <VStack v-if="commentLengthLimit">
                <CommonInputContainer>
                    <input class="outline-none px-3 py-1" type="number" :min="0" :max="50" v-model="commentLength" />
                </CommonInputContainer>
            </VStack>
            <Switch v-model="commentLengthLimit" class="mx-5" />
        </SettingsItem>
        <SettingsItem :label="$t('settings.speech.nameLengthLimit')">
            <VStack v-if="nameLengthLimit">
                <CommonInputContainer>
                    <input class="outline-none px-3 py-1" type="number" :min="0" :max="50" v-model="nameLength" />
                </CommonInputContainer>
            </VStack>
            <Switch v-model="nameLengthLimit" class="mx-5" />
        </SettingsItem>
    </SettingsGroup>

    <SettingsGroup :label="$t('settings.speech.excludedUser')">
        <CommonInputContainer class="border-none">
            <textarea class="font-mono px-5 py-3 outline-none" v-model="excludedUser"></textarea>
        </CommonInputContainer>
    </SettingsGroup>

    <SettingsGroup>
        <SettingsItem :label="$t('settings.speech.speechFormat')">
            <SettingsControl class="w-full">
                <CommonInputContainer class="w-full">
                    <input class="outline-none px-3 py-1" v-model="speechFormat" />
                </CommonInputContainer>
            </SettingsControl>
        </SettingsItem>
        <template #footer>
            <code class="select-text bg-subtle-bg-4 text-accent-700 dark:text-white px-1 py-0.5 rounded-md">{comment}</code> = 留言 | 
            <code class="select-text bg-subtle-bg-4 text-accent-700 dark:text-white px-1 py-0.5 rounded-md">{name}</code> = 名稱 | 
            <code class="select-text bg-subtle-bg-4 text-accent-700 dark:text-white px-1 py-0.5 rounded-md">{nickname}</code> = 暱稱 or 名稱
        </template>
    </SettingsGroup>

    <SettingsGroup :label="$t('settings.speech.speechReplacement')">
        <SpeechDictionaryList :entries="speechDict" />
    </SettingsGroup>
</template>