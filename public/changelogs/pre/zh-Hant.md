```md mofu-release
# v26.1201.0
## 新增
- Twitch: 初步支援 Twitch 公告、訂閱、揪團等通知
- 將前端 Tauri 代碼抽象化；初步實作 Electron 版後端
```

```md mofu-release
# v26.1126.0
## 新增
- Twitch: 實作 Hermes 客戶端以取得他台忠誠點數、自訂強化道具兌換（實驗性）
    - 此功能尚未通過測試和驗證，有可能不完整或容易發生錯誤
- UX: 新增查看後端除錯記錄的功能
## 修正
- macOS: 修正讀取記錄後出現 `Invalid Date` 錯誤的問題
```

```md mofu-release
# v26.1125.0
## 新增
- Twitch: 初步支援 Twitch 忠誠點數、自訂強化道具
- Twitch: 初步支援 Twitch 頻道觀眾、追隨者數量等資訊顯示
- 初步支援 OneComme 模板相容伺服器
```

```md mofu-release
# v26.1123.0
## 新增
- UI: 暗色模式初步支援
- UI: 部分元件微調
- UX: 新增多語言支援
## 調整
- 版本號更換為以日期計算
## 修正
- Twitch: 嘗試修正 token 過期或無效後無法重新登入的問題
```

```md mofu-release
# v0.0.1
2026-11-21
## 新增
- UI: 主色調設定初步支援
- Twitch: 初步支援 Twitch 聊天室
```

```md mofu-release
# 初始版本
2026-11-18
- UX: 設定格式以 OneComme 為底，新增 {{ PRODUCT_NAME }} 專屬欄位
    - 預設為自動匯入 OneComme 設定
- UI: 已完成原型
- Twitch: 初步支援 Twitch 登入流程
- 開發首日
```