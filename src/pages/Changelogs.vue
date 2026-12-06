<script setup lang="tsx">
import { Backend } from '@/backend';
import ContainerFrame from '@/components/ContainerFrame.vue';
import TitleBar from '@/components/TitleBar.vue';
import CollapsedPanel from '@/components/ui/CollapsedPanel.vue';
import MofuChatBrand from '@/components/ui/MofuChatBrand.vue';
import VStack from '@/components/ui/view/VStack.vue';
import { PRODUCT_NAME } from '@/constants';
import { defineComponent, h, watch } from 'vue';
import { useI18n } from 'vue-i18n';

const i18n = useI18n();

watch(() => i18n.locale.value, () => { 
    Backend.window.setTitle(i18n.t("menu.main.changelogs"));
}, {
    immediate: true
});

const Version = defineComponent({
    render() {
        return h("div", {
            class: "version"
        }, () => this.$slots.default && this.$slots.default());
    }
});
</script>

<style lang="scss" scoped>

@layer components {
    .pre-beta-panel {
        width: calc(650px + var(--spacing) * 10);
    }

    .version {
        display: flex;
        flex-direction: column;

        font-size: 14px;
        color: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 30% / 1);
        background: var(--color-accent-subtle-bg-2);
        width: 100vw;
        max-width: 650px;
        border-radius: calc(var(--spacing) * 3);
        margin-inline: calc(var(--spacing) * 5);
        padding-inline: calc(var(--spacing) * 7);
        padding-block: calc(var(--spacing) * 3);

        &:where(.scheme-only-dark *) {
            color: hsla(var(--mofu-accent-color-h) var(--mofu-accent-color-s) 80% / 1);
        }

        h1, h2, h3, h4, h5, h6 {
            font-weight: 900;
        }

        h1 {
            margin-top: 0.25em;
            margin-bottom: 0.5em;
            font-size: 1.2em;
        }

        h2 {
            margin-top: 0.25em;
            font-size: 1.15em;
        }

        ul {
            display: flex;
            flex-direction: column;
            gap: calc(var(--spacing) * 0.5);
            list-style-type: disc;
            margin-left: calc(var(--spacing) * 4.5);
            margin-block: 0.2em; //calc(var(--spacing) * 0.5); 

            ul {
                font-size: 90%;
                opacity: 70%;
                list-style: circle;
            }
        }

        code {
            background: var(--color-accent-subtle-bg-2);
            border: 1px solid var(--color-accent-subtle-bg-3);
            margin-inline: 0.1em;
            padding-inline: 0.33em;
            padding-block: 0.15em;
            border-radius: 0.5em;
            vertical-align: middle;
        }
    }
}
</style>

<template>
    <ContainerFrame>
        <TitleBar :title="$t('menu.main.changelogs')" />

        <VStack lang="zh-Hant" alignment="center" :spacing="4" class="shrink! select-text py-5 overflow-auto text-accent-700 dark:text-accent-300">
            <Version>
                <h1><MofuChatBrand version="v26.1206.0" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>Twitch/UX: 在共享聊天室的時候，若非自己台的留言則會顯示留言的聊天室</li>
                    <li>UX: 新增了Twitch/YT相關設定</li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>UX: 調色盤 UI 在地化</li>
                </ul>
                <h2>調整</h2>
                <ul>
                    <li>設定 .json 檔案格式調整，版本號遞增為 2</li>
                </ul>
            </Version>

            <Version>
                <h1><MofuChatBrand version="v26.1205.1" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>UX: 調色盤下方的色相拉桿新增開關
                        <ul>
                            <li>可以切換拉桿上顯示的色相「是否套用目前飽和度和明度設定」</li>
                            <li>舉例來說，若關閉此開關，當飽和度為 0，則色相拉桿會呈現單一灰階色</li>
                            <li>舉例來說，若開啟此開關，當飽和度為 0，則色相拉桿會呈現彩色</li>
                        </ul>
                    </li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>UX: 修正調色盤按下去若沒有移動滑鼠則不會觸發選色的問題</li>
                </ul>
                <h2>調整</h2>
                <ul>
                    <li>其他 UI 介面元素微調</li>
                </ul>
            </Version>
            
            <Version>
                <h1><MofuChatBrand version="v26.1205.0" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>UX: 調色盤支援 RGB Hex 色碼直接輸入</li>
                    <li>UX: 調色盤新增色相環，以更直覺的方式設定色相</li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>UI: 修正調色盤使用的色彩空間名稱（HSL → HSV）</li>
                    <li>UI: 修正調色盤使用拉桿選色時不會即時更新顯示顏色的問題</li>
                    <li>YouTube: 將聊天室輪詢間隔拉長為 1 秒</li>
                </ul>
            </Version>

            <Version>
                <h1><MofuChatBrand version="v26.1204.1" /></h1>
                <h2>調整</h2>
                <ul>
                    <li>UI: 包含對話框、更新記錄在內的介面微調</li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>UI: 修正一些暗色模式未套用正確顏色的問題</li>
                </ul>
            </Version>

            <Version>
                <h1><MofuChatBrand version="v26.1204.0" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>App 開始收錄更新記錄</li>
                    <li>YouTube 平台實驗性支援    
                        <ul>
                            <li>僅有支援基本聊天室顯示，尚未支援會員、超級留言等功能</li>
                        </ul>
                    </li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>UI: 修正某些地方未套用正確主色調的問題</li>
                </ul>
                <h2>調整</h2>
                <ul>
                    <li>UI: 切換暗色模式、主色調時，現在會在切換過程讓顏色漸變</li>
                </ul>
            </Version>

            <Version>
                <h1><MofuChatBrand version="v26.1203.6" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>UX: 支援自我更新</li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>Twitch: 修正斷線後沒有重新連線的問題</li>
                    <li>UX: 在 macOS 以外平台，關閉視窗現在會詢問是否關閉程式，而非常駐後台</li>
                    <li>UX: 現在不會讓多個 {{ PRODUCT_NAME }} 同時運行</li>
                </ul>
            </Version>
            
            <Version>
                <h1><MofuChatBrand version="v26.1203.0" /></h1>
                <h2>新增</h2>
                <ul>
                    <li>UX: 初次開啟時顯示歡迎；允許一鍵匯入 OneComme 設定</li>
                    <li>UI: {{ PRODUCT_NAME }} 終於有了像樣的 Logo</li>
                </ul>
                <h2>修正</h2>
                <ul>
                    <li>Twitch: 嘗試修正 token 過期或無效後不會嘗試再次開始登入流程</li>
                    <li>UX: 在 macOS 以外平台，關閉視窗現在會詢問是否關閉程式，而非常駐後台</li>
                    <li>UX: 現在不會讓多個 {{ PRODUCT_NAME }} 同時運行</li>
                </ul>
                <h2>其他</h2>
                <ul>
                    <li>首次於 GitHub 釋出開發版</li>
                </ul>
            </Version>

            <CollapsedPanel label="釋出前更新記錄" class="pre-beta-panel">
                <VStack :spacing="4" class="py-4">
                    <Version>
                        <h1><MofuChatBrand version="v26.1201.0" /></h1>
                        <h2>新增</h2>
                        <ul>
                            <li>Twitch: 初步支援 Twitch 公告、訂閱、揪團等通知</li>
                            <li>將前端 Tauri 代碼抽象化；初步實作 Electron 版後端</li>
                        </ul>
                    </Version>

                    <Version>
                        <h1><MofuChatBrand version="v26.1126.0" /></h1>
                        <h2>新增</h2>
                        <ul>
                            <li>Twitch: 實作 Hermes 客戶端以取得他台忠誠點數、自訂強化道具兌換（實驗性）
                                <ul>
                                    <li>此功能尚未通過測試和驗證，有可能不完整或容易發生錯誤</li>  
                                </ul>
                            </li>
                            <li>UX: 新增查看後端除錯記錄的功能</li>
                        </ul>
                        <h2>修正</h2>
                        <ul>
                            <li>macOS: 修正讀取記錄後出現 <code>Invalid Date</code> 錯誤的問題</li>
                        </ul>
                    </Version>
                    
                    <Version>
                        <h1><MofuChatBrand version="v26.1125.0" /></h1>
                        <h2>新增</h2>
                        <ul>
                            <li>Twitch: 初步支援 Twitch 忠誠點數、自訂強化道具</li>
                            <li>Twitch: 初步支援 Twitch 頻道觀眾、追隨者數量等資訊顯示</li>
                            <li>初步支援 OneComme 模板相容伺服器</li>
                        </ul>
                    </Version>

                    <Version>
                        <h1><MofuChatBrand version="v26.1123.0" /></h1>
                        <h2>新增</h2>
                        <ul>
                            <li>UI: 暗色模式初步支援</li>
                            <li>UI: 部分元件微調</li>
                            <li>UX: 新增多語言支援</li>
                        </ul>
                        <h2>調整</h2>
                        <ul>
                            <li>版本號更換為以日期計算</li>
                        </ul>
                        <h2>修正</h2>
                        <ul>
                            <li>Twitch: 嘗試修正 token 過期或無效後無法重新登入的問題</li>
                        </ul>
                    </Version>

                    <Version>
                        <h1><MofuChatBrand version="v0.0.1" /></h1>
                        <p>2026-11-21</p>
                        <h2>新增</h2>
                        <ul>
                            <li>UI: 主色調設定初步支援</li>
                            <li>Twitch: 初步支援 Twitch 聊天室</li>
                        </ul>
                    </Version>

                    <Version>
                        <h1><MofuChatBrand version="初始版本" /></h1>
                        <p>2026-11-18</p>
                        <ul>
                            <li>UX: 設定格式以 OneComme 為底，新增 {{ PRODUCT_NAME }} 專屬欄位
                                <ul>
                                    <li>預設為自動匯入 OneComme 設定</li>
                                </ul>
                            </li>
                            <li>UI: 已完成原型</li>
                            <li>Twitch: 初步支援 Twitch 登入流程</li>
                            <li>開發首日</li>
                        </ul>
                    </Version>
                </VStack>
            </CollapsedPanel>
        </VStack>
    </ContainerFrame>
</template>