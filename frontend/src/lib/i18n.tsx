import { createContext, useContext, useEffect, useMemo, useState } from "react";

export type Locale = "zh" | "en";

const LOCALE_STORAGE_KEY = "tcanvas.locale";

function detectInitialLocale(): Locale {
  if (typeof window === "undefined") return "zh";
  try {
    const saved = window.localStorage.getItem(LOCALE_STORAGE_KEY);
    if (saved === "zh" || saved === "en") return saved;
  } catch {
    // Ignore storage access errors
  }
  const lang = (navigator.language || "").toLowerCase();
  return lang.startsWith("zh") ? "zh" : "en";
}

export const translations = {
  zh: {
    // TopHud
    onlineCount: (n: number) => `${n} 在线`,
    backendOfflineRetry: "离线 · 重连",
    backendOfflineTitle: "点击重连本地服务",
    connectedBackendTitle: (port: number) => `已连接本地 P2P 服务 (TCP :${port})`,
    roomTooltip: (user: string, port: number) => `用户：${user} · P2P 端口：${port || "离线"}`,
    invite: "邀请",
    inviteTeammates: "邀请协作者",
    editName: "修改昵称",
    editNameTooltip: (name: string) => `${name} · 点击修改昵称`,
    followPeer: (name: string) => `跟随 ${name}`,
    followingPeer: (name: string) => `正跟随 ${name}`,
    stopFollowing: (name: string) => `停止跟随 ${name}`,
    followHint: "点击跟随队友视角与滚动",
    detachFollowHint: "点击或滚动取消跟随",
    roomChat: "房间聊天",
    toggleRoomChat: "开关房间聊天",
    settings: "设置",
    switchToLight: "切换浅色模式",
    switchToDark: "切换深色模式",
    switchLanguage: "切换为英文",
    langToggleLabel: "EN",

    // Settings popover
    theme: "外观主题",
    themeDark: "深色",
    themeLight: "浅色",
    language: "界面语言",
    langZh: "中文",
    langEn: "EN",
    fontSize: "内容字号",
    decreaseFont: "减小字号",
    resetFont: "重置默认字号 (15px)",
    increaseFont: "增大字号",
    autoSave: "自动保存到本地",
    connectPeer: "直连节点",
    connectPeerBtn: "连接",
    killLocalShells: "终止本地共享终端",

    // Invite dialog
    inviteTitle: "邀请",
    closeInvite: "关闭",
    inviteTabBrowser: "浏览器",
    inviteTabApp: "客户端",
    inviteLink: "邀请链接",
    copy: "复制",
    copied: "已复制",
    copyFailed: "复制失败，请手动选中复制",
    copyAria: (label: string) => `复制${label}`,
    copiedAria: (label: string) => `${label}已复制`,
    customHost: "自定义 IP",
    customHostPlaceholder: "例如 192.168.1.23",
    customHostDone: "完成",
    invalidIpHint: "请输入有效的局域网 IPv4 地址",
    browserLocalOnlyHost: "当前仅限本机访问，请用 --bind 0.0.0.0 重启后分享。",
    browserLocalOnlyGuest: "房主未开放局域网访问，请联系房主开启。",
    browserTrustHint: "访客共享当前终端与工作区，请仅在可信局域网使用",
    roomToken: "房间口令",
    joinCommand: "启动命令",
    directP2pAddr: "P2P 直连地址",
    tokenSpecialCharNote: "口令含特殊字符，请按终端规则转义后传入 --room。",
    serviceDisconnected: "服务已断开，重连后即可邀请。",

    // Name dialog
    renameTitle: "修改昵称",
    chooseNameTitle: "设置昵称",
    guestNameHint: "浏览器访客模式 · 共享画布与终端",
    hostNameHint: "用于光标、聊天与评论显示",
    nicknameLabel: "昵称",
    nicknamePlaceholder: "输入昵称",
    nicknameInvalid: "请输入 1–24 个有效字符",
    nicknameSavedHint: "保存在当前浏览器，无需注册",
    nicknameSaveFailed: "保存失败，请检查服务连接",
    saving: "保存中…",
    saveName: "保存",
    enterRoom: "进入房间",
    cancelEdit: "取消",

    // Empty canvas overlay
    emptyTitleOffline: "后端未连接",
    emptyHintConnected: "新建窗口，或直接拖入文件开始",
    emptyHintOffline: "启动本地服务以开始协作",
    newTerminal: "新建终端",
    openFile: "打开文件",
    newMarkdown: "新建文档",
    emptyShortcutCommands: "命令",
    emptyShortcutTui: "快捷指令",

    // BottomDock
    dockAria: "画布工具栏",
    dockTerminal: "终端",
    dockMarkdown: "文档",
    dockCode: "代码",
    dockImage: "图片",
    dockMount: "文件",
    dockMountTitle: "挂载本地文档、代码或图片到画布",
    dockNewPrefix: (label: string) => `新建${label}`,
    toolSelect: "选择与交互 (V)",
    toolPan: "平移画布 (H 或按住空格)",
    toolDraw: "自由画笔 (B)",
    toolErase: "橡皮擦 (E)",
    brushColorTitle: "画笔颜色",
    brushCustomColor: "自定义颜色",
    brushSizeTitle: "笔刷粗细",
    undoStroke: "撤销",
    undoStrokeTitle: "撤销上一笔 (Ctrl+Z)",
    clearCanvas: "清空笔迹",
    clearCanvasTitle: "清空背景画布上的所有笔迹",
    toastCanvasCleared: "已清空背景画布笔迹",
    toastDrawingOffline: "画布连接尚未恢复，暂时无法绘图、撤销或清空笔迹",
    toastDrawingFailed: "部分笔迹未确认同步，请在重新连接后核对画布",
    zoomOut: "缩小 (Ctrl -)",
    zoomIn: "放大 (Ctrl +)",
    zoomReset: "重置 100% / 适应全部 (0)",
    commandPaletteTitle: (mod: string) => `命令面板 (${mod}K)`,

    // CanvasWindow
    commentsTitle: "只读评论（不修改原文）",
    syncOnTitle: "已开启同步滚动（内容始终实时同步）",
    syncOffTitle: "同步滚动此窗口（关闭时独立滚动）",
    syncOn: "已同步",
    syncOff: "同步",
    closeWindow: (title: string) => `关闭 ${title}`,
    scrollPresenceAria: "协作者滚动位置",
    jumpToPeerPos: (name: string) => `跳转到 ${name} 当前位置`,
    resizeWindow: "拖拽调整大小",

    // Terminal status
    termReconnecting: "重连中",
    termRunning: "运行中",
    termSnapshot: "历史快照",
    termOffline: "宿主离线",
    termHostOffline: (host: string) => `该终端已离线。宿主 ${host} 已断开连接，当前只能查看最后的输出。`,
    termConnectionLost: "与房间的连接已断开，正在重连。终端暂时只读。",
    termProcessExited: "终端进程已退出。这里只保留最后的输出。",
    termExited: "已退出",
    termScrollBottom: "滚动到底部",
    termReadOnly: "只读",
    termNoOutput: "暂无历史输出",
    termNewOnHost: "在房主机器新建",
    termNewLocal: "新建终端",

    // Markdown / Code / Image headers & widgets
    mdRender: "预览",
    mdSource: "源码",
    mdSwitchToSource: "切换到源码模式",
    mdSwitchToRender: "切换到可视化编辑模式",
    mdDiffTitle: (path: string) => `覆盖前差异对比 · ${path}`,
    mdBack: "返回",
    mdOverwriteLocal: "覆盖本地文件",
    mdHeading: "标题",
    mdBold: "粗体 (Ctrl+B)",
    mdItalic: "斜体 (Ctrl+I)",
    mdInlineCode: "行内代码",
    mdBlockquote: "引用",
    mdTaskList: "任务列表",
    mdInsertTable: "插入表格",
    mdClickToEdit: "直接点击编辑",
    mdSourceLabel: "Markdown 源码",
    mdAlignTables: "对齐表格 · ^F",
    mdUnsaved: "未保存修改 ·",
    mdDiff: "对比",
    mdSaveCopy: "另存副本",
    saveShortcutTitle: (mod: string) => `保存到本地 (${mod}S)`,
    saveBtn: (mod: string) => `保存 ${mod}S`,
    saveAsUnverifiedTitle: "未验证本地绑定，另存为新副本",
    saveAsScratchTitle: "保存到本地磁盘",
    saveAsUnbound: "未绑定 · 另存为",
    saveAs: "另存为",
    localSyncedTitle: "已与本地文件同步",
    localSynced: "已同步",
    imageSave: "保存",
    imageClickPinTitle: "点击图片任意位置放置协作标记",

    // CommentDrawer
    commentsHeader: "评论",
    readOnlyBadge: "只读",
    hideDone: "隐藏已解决",
    showAll: "全部",
    closeComments: "关闭评论",
    noOpenComments: "暂无未解决评论",
    noComments: "暂无评论",
    commentsSubHint: "在此发表评审意见，不会改动原内容。",
    reopenComment: "重新打开",
    resolveComment: "标记已解决",
    anchorLabel: (a: string) => `锚点: ${a}`,
    generalComment: "普通评论",
    commentPlaceholder: "输入评论…",
    sendComment: "发送评论",

    // RoomChatPanel
    closeChat: "关闭聊天",
    chatEmptyTitle: "局域网 P2P 聊天已就绪",
    chatEmptySub: "消息在节点间直连同步，无需云端服务器。",
    chatPlaceholder: "发送消息给房间成员…",
    sendChat: "发送消息",

    // SecurityToast
    shellRequestText: "请求在本机开启共享终端",
    allow: "允许",
    deny: "拒绝",

    // CommandPalette
    cmdNewTerm: "新建本地终端 (PTY)",
    cmdNewMd: "新建 Markdown 文档",
    cmdNewCode: "新建代码卡片",
    cmdNewImg: "上传图片 / 架构图",
    cmdNewImgHint: "或粘贴 ⌘V",
    cmdMountFile: "挂载工作区文件…",
    cmdMountHint: "本地磁盘同步",
    cmdSaveAll: "保存所有修改与房间快照",
    cmdFitAll: "所有窗口适应视图",
    cmdHostShell: "请求远程 @host 共享终端",
    cmdKillShells: "紧急终止所有本地共享终端",
    catCreate: "新建",
    catLocalSync: "本地同步",
    catCanvas: "画布",
    catP2pShell: "共享终端",
    catSecurity: "安全",
    catCollaborators: "协作者",
    palettePlaceholder: "搜索命令或输入指令 (:new shell, :new text, :goto 0 0, :save)…",
    tuiModePrefix: "指令模式 · 按",
    tuiModeRun: "执行",
    paletteEmptyTui: "按 Enter 执行指令",
    paletteEmpty: "无匹配命令",

    // WorkspaceFilePicker
    mountFileTitle: "挂载工作区文件",
    osDialog: "系统选择",
    closePicker: "关闭",
    goUp: "上级",
    filterFilesPlaceholder: "筛选当前目录文件…",
    loadingDir: "加载目录中…",
    noFilesFound: "未找到文件",
    dirTag: "目录",

    // EdgePeerIndicators
    jumpToPeer: (name: string, act: string) => `跳转到 ${name} (${act})`,

    // Status pills & Drag overlay & Toasts
    syncing: "正在同步",
    offlinePending: "离线待同步",
    retrySaveTitle: "点击重试保存",
    offlineDraftsBanner: (n: number) => `本机有 ${n} 个离线草稿`,
    offlineDraftsConfirm: (token: string, titles: string) =>
      `将这些草稿共享到房间 ${token}？\n${titles}`,
    shareToRoom: "共享到房间",
    later: "稍后",
    dropOverlay: "松开以添加文档、代码或图片到画布",

    // Peer activity defaults
    peerOnlineLan: "局域网在线",
    peerJoined: "已加入",
    peerActive: "在线",

    // Toasts
    toastConcurrentDraft: "检测到并发修改，已将你的草稿保存至独立恢复窗口",
    toastRoomSavedAgain: "房间已恢复保存",
    toastRoomSaveRetrying: "房间保存失败，正在重试…",
    toastPeerJoined: (name: string) => `${name} 加入了房间`,
    toastSyncScrollOnPeer: (by: string, title: string) => `${by} 开启了「${title}」同步滚动`,
    toastSyncScrollOffPeer: (by: string, title: string) => `${by} 关闭了「${title}」同步滚动`,
    toastShellApproved: (host: string) => `${host} 批准了你的共享终端请求`,
    toastShellDenied: (host: string) => `${host} 拒绝了你的共享终端请求`,
    toastFollowing: (name: string) => `正在跟随 ${name} · 滚动或按 Esc 取消`,
    toastSyncPending: "房间同步中，修改已加入队列",
    toastRoomSaveFailed: "房间保存失败，请连接后重试",
    toastSavedAll: "已保存房间与本地修改",
    toastSavedPartial: "房间已保存，部分本地文件需手动处理",
    toastOfflineCacheFailed: "浏览器存储不足，离开前请另存副本",
    toastOfflineDraftSaved: "离线草稿已暂存于本浏览器",
    toastCannotReadFile: (p: string) => `无法读取 ${p}`,
    toastStartBackendForPty: "请先启动本地后端服务以创建终端",
    toastKilledShells: (n: number) => `已终止 ${n} 个本地共享终端`,
    toastNoLocalShells: "当前没有运行中的本地共享终端",
    toastSentHostShellReq: "已向房间发送 @host 共享终端请求",
    toastConnectBackendFirst: "请先连接本地后端服务",
    toastJumpedTo: (x: number, y: number) => `已跳转到 (${x}, ${y})`,
    toastDetachedFollow: "已退出跟随模式",
    toastFontSize: (px: number) => `字号：${px}px`,
    toastAutoSaveOn: "已开启自动保存到本地",
    toastAutoSaveOff: "已切换为手动保存",
    toastPeerConnected: (addr: string) => `已连接节点 ${addr}`,
    toastPeerConnectFailed: (addr: string) => `连接 ${addr} 失败（请检查口令与端口）`,
    toastAuthorizedShell: (name: string) => `已允许 ${name} 的共享终端`,
    toastDeniedShell: (name: string) => `已拒绝 ${name} 的共享终端请求`,
    toastSavedImage: (name: string) => `已保存 ${name}`,
    toastCommentAdded: "评论已添加",
    toastCommentFailed: "未收到发送确认，草稿已保留。请先检查评论列表再重试。",
    toastCommentStatusFailed: "未收到评论状态更新确认，请检查连接后重试。",
    toastSyncScrollOn: (title: string) => `已开启「${title}」同步滚动`,
    toastSyncScrollOff: (title: string) => `已关闭「${title}」同步滚动`,
    toastScrolledTo: (label: string) => `已滚动至 ${label}`,
    toastTermInputFailed: "终端输入失败，请检查宿主连接",
    toastAlignedTables: "已对齐 Markdown 表格",
    toastPinnedLines: (a: number, b: number) => `已高亮标记 L${a}–L${b}`,
    toastJumpedToPeer: (name: string) => `已跳转到 ${name}`,
    toastThemeLight: "已切换浅色模式",
    toastThemeDark: "已切换深色模式",
  },
  en: {
    // TopHud
    onlineCount: (n: number) => `${n} online`,
    backendOfflineRetry: "Offline · Retry",
    backendOfflineTitle: "Click to reconnect to local backend",
    connectedBackendTitle: (port: number) => `Connected to local P2P backend (TCP :${port})`,
    roomTooltip: (user: string, port: number) => `User: ${user} · P2P port: ${port || "offline"}`,
    invite: "Invite",
    inviteTeammates: "Invite collaborators",
    editName: "Rename",
    editNameTooltip: (name: string) => `${name} · Click to rename`,
    followPeer: (name: string) => `Follow ${name}`,
    followingPeer: (name: string) => `Following ${name}`,
    stopFollowing: (name: string) => `Stop following ${name}`,
    followHint: "Follow peer viewport & scroll",
    detachFollowHint: "Click or scroll to detach",
    roomChat: "Room Chat",
    toggleRoomChat: "Toggle room chat",
    settings: "Settings",
    switchToLight: "Switch to light mode",
    switchToDark: "Switch to dark mode",
    switchLanguage: "Switch to Chinese",
    langToggleLabel: "中文",

    // Settings popover
    theme: "Theme",
    themeDark: "Dark",
    themeLight: "Light",
    language: "Language",
    langZh: "中文",
    langEn: "EN",
    fontSize: "Font Size",
    decreaseFont: "Decrease font size",
    resetFont: "Reset to default (15px)",
    increaseFont: "Increase font size",
    autoSave: "Auto-save local files",
    connectPeer: "Connect Peer",
    connectPeerBtn: "Connect",
    killLocalShells: "Stop Local Shared Shells",

    // Invite dialog
    inviteTitle: "Invite",
    closeInvite: "Close",
    inviteTabBrowser: "Browser",
    inviteTabApp: "Desktop App",
    inviteLink: "Invite Link",
    copy: "Copy",
    copied: "Copied",
    copyFailed: "Copy failed — select and copy manually",
    copyAria: (label: string) => `Copy ${label}`,
    copiedAria: (label: string) => `${label} copied`,
    customHost: "Custom IP",
    customHostPlaceholder: "e.g. 192.168.1.23",
    customHostDone: "Done",
    invalidIpHint: "Enter a valid LAN IPv4 address",
    browserLocalOnlyHost: "Localhost only. Restart with --bind 0.0.0.0 for LAN access.",
    browserLocalOnlyGuest: "LAN access is disabled. Ask the host to enable it.",
    browserTrustHint: "Guests share this terminal & workspace · Trusted LAN only",
    roomToken: "Room Token",
    joinCommand: "Join Command",
    directP2pAddr: "Direct P2P Address",
    tokenSpecialCharNote: "Token has special characters — escape it for --room in your shell.",
    serviceDisconnected: "Disconnected. Reconnect to invite collaborators.",

    // Name dialog
    renameTitle: "Rename",
    chooseNameTitle: "Your Name",
    guestNameHint: "Browser guest · shares canvas and terminal",
    hostNameHint: "Shown on cursors, chat, and comments",
    nicknameLabel: "Display name",
    nicknamePlaceholder: "Enter your name",
    nicknameInvalid: "Use 1–24 valid characters",
    nicknameSavedHint: "Saved locally in this browser, no account needed",
    nicknameSaveFailed: "Could not save name. Check backend connection.",
    saving: "Saving…",
    saveName: "Save",
    enterRoom: "Join Room",
    cancelEdit: "Cancel",

    // Empty canvas overlay
    emptyTitleOffline: "Backend offline",
    emptyHintConnected: "Open a window or drop a file to start",
    emptyHintOffline: "Start the local backend to begin",
    newTerminal: "Terminal",
    openFile: "Open File",
    newMarkdown: "Markdown",
    emptyShortcutCommands: "Commands",
    emptyShortcutTui: "TUI bar",

    // BottomDock
    dockAria: "Workspace dock",
    dockTerminal: "Terminal",
    dockMarkdown: "Markdown",
    dockCode: "Code",
    dockImage: "Image",
    dockMount: "Mount",
    dockMountTitle: "Mount a local Markdown, Code, or Image file",
    dockNewPrefix: (label: string) => `New ${label}`,
    toolSelect: "Select / Interact (V)",
    toolPan: "Pan Canvas (H or hold Space)",
    toolDraw: "Freehand Brush (B)",
    toolErase: "Eraser (E)",
    brushColorTitle: "Brush color",
    brushCustomColor: "Custom color",
    brushSizeTitle: "Brush size",
    undoStroke: "Undo",
    undoStrokeTitle: "Undo last stroke (Ctrl+Z)",
    clearCanvas: "Clear ink",
    clearCanvasTitle: "Clear all strokes on the background canvas",
    toastCanvasCleared: "Cleared background canvas strokes",
    toastDrawingOffline: "Drawing, undo and clear are unavailable until the canvas reconnects.",
    toastDrawingFailed: "Some drawing changes are unconfirmed. Check the canvas after reconnecting.",
    zoomOut: "Zoom out (Ctrl -)",
    zoomIn: "Zoom in (Ctrl +)",
    zoomReset: "Reset 100% / Fit All (0)",
    commandPaletteTitle: (mod: string) => `Command Palette (${mod}K)`,

    // CanvasWindow
    commentsTitle: "Review comments (non-destructive)",
    syncOnTitle: "Sync Scroll ON (content always syncs live)",
    syncOffTitle: "Enable Sync Scroll for this window",
    syncOn: "Sync ON",
    syncOff: "Sync",
    closeWindow: (title: string) => `Close ${title}`,
    scrollPresenceAria: "Collaborator scroll positions",
    jumpToPeerPos: (name: string) => `Jump to ${name}'s position`,
    resizeWindow: "Drag to resize",

    // Terminal status
    termReconnecting: "Reconnecting",
    termRunning: "Live",
    termSnapshot: "Snapshot",
    termOffline: "Host offline",
    termHostOffline: (host: string) => `Terminal offline. Host ${host} disconnected. Only the last output is available.`,
    termConnectionLost: "Room connection lost. The terminal is read-only while reconnecting.",
    termProcessExited: "The terminal process exited. Only the last output is available.",
    termExited: "Exited",
    termScrollBottom: "Scroll to bottom",
    termReadOnly: "Read-only",
    termNoOutput: "No output available",
    termNewOnHost: "New on host",
    termNewLocal: "New shell",

    // Markdown / Code / Image headers & widgets
    mdRender: "Render",
    mdSource: "Source",
    mdSwitchToSource: "Switch to Markdown source",
    mdSwitchToRender: "Switch to rendered Markdown",
    mdDiffTitle: (path: string) => `Diff before overwriting ${path}`,
    mdBack: "Back",
    mdOverwriteLocal: "Overwrite Local",
    mdHeading: "Heading",
    mdBold: "Bold (Ctrl+B)",
    mdItalic: "Italic (Ctrl+I)",
    mdInlineCode: "Inline Code",
    mdBlockquote: "Blockquote",
    mdTaskList: "Task Checklist",
    mdInsertTable: "Insert Table",
    mdClickToEdit: "Click to edit",
    mdSourceLabel: "Markdown Source",
    mdAlignTables: "Align Tables · ^F",
    mdUnsaved: "Unsaved ·",
    mdDiff: "Diff",
    mdSaveCopy: "Save Copy",
    saveShortcutTitle: (mod: string) => `Save to disk (${mod}S)`,
    saveBtn: (mod: string) => `Save ${mod}S`,
    saveAsUnverifiedTitle: "No verified local binding — save a separate copy",
    saveAsScratchTitle: "Save a copy to disk",
    saveAsUnbound: "Unbound · Save As",
    saveAs: "Save As",
    localSyncedTitle: "Synced with local disk",
    localSynced: "Synced",
    imageSave: "Save",
    imageClickPinTitle: "Click anywhere to place your discussion pin",

    // CommentDrawer
    commentsHeader: "Comments",
    readOnlyBadge: "Read-only",
    hideDone: "Hide done",
    showAll: "All",
    closeComments: "Close comments",
    noOpenComments: "No open comments yet",
    noComments: "No comments yet",
    commentsSubHint: "Comment here without modifying the underlying content.",
    reopenComment: "Reopen comment",
    resolveComment: "Mark resolved",
    anchorLabel: (a: string) => `Anchor: ${a}`,
    generalComment: "General comment",
    commentPlaceholder: "Add a comment…",
    sendComment: "Send comment",

    // RoomChatPanel
    closeChat: "Close chat",
    chatEmptyTitle: "LAN P2P chat ready",
    chatEmptySub: "Messages sync directly across peers with no cloud server.",
    chatPlaceholder: "Message this room…",
    sendChat: "Send message",

    // SecurityToast
    shellRequestText: "requests a shared shell on your machine",
    allow: "Allow",
    deny: "Deny",

    // CommandPalette
    cmdNewTerm: "New Local Terminal (PTY)",
    cmdNewMd: "New Markdown Document",
    cmdNewCode: "New Code Card",
    cmdNewImg: "Upload Image / Diagram",
    cmdNewImgHint: "or paste ⌘V",
    cmdMountFile: "Mount Workspace File…",
    cmdMountHint: "Real disk sync",
    cmdSaveAll: "Save All Files & Room Snapshot",
    cmdFitAll: "Fit All Windows",
    cmdHostShell: "Request Remote @host Shell",
    cmdKillShells: "Stop All Local Shared Shells",
    catCreate: "Create",
    catLocalSync: "Local Sync",
    catCanvas: "Canvas",
    catP2pShell: "P2P Shell",
    catSecurity: "Security",
    catCollaborators: "Peers",
    palettePlaceholder: "Search commands or run TUI (:new shell, :new text, :goto 0 0, :save)…",
    tuiModePrefix: "TUI Mode · Press",
    tuiModeRun: "to run",
    paletteEmptyTui: "Press Enter to execute",
    paletteEmpty: "No matching commands",

    // WorkspaceFilePicker
    mountFileTitle: "Mount Workspace File",
    osDialog: "OS Dialog",
    closePicker: "Close",
    goUp: "Up",
    filterFilesPlaceholder: "Filter files in folder…",
    loadingDir: "Loading…",
    noFilesFound: "No files found",
    dirTag: "dir",

    // EdgePeerIndicators
    jumpToPeer: (name: string, act: string) => `Jump to ${name} (${act})`,

    // Status pills & Drag overlay & Toasts
    syncing: "Syncing",
    offlinePending: "Pending",
    retrySaveTitle: "Click to retry save",
    offlineDraftsBanner: (n: number) => `${n} local offline draft${n === 1 ? "" : "s"}`,
    offlineDraftsConfirm: (token: string, titles: string) =>
      `Share these drafts to room #${token}?\n${titles}`,
    shareToRoom: "Share to room",
    later: "Later",
    dropOverlay: "Drop Markdown, Code, or Image onto the canvas",

    // Peer activity defaults
    peerOnlineLan: "Online on LAN",
    peerJoined: "Joined",
    peerActive: "Active",

    // Toasts
    toastConcurrentDraft: "Concurrent change detected — draft saved to a recovered window",
    toastRoomSavedAgain: "Room saved",
    toastRoomSaveRetrying: "Room save failed, retrying…",
    toastPeerJoined: (name: string) => `${name} joined the room`,
    toastSyncScrollOnPeer: (by: string, title: string) => `${by} enabled Sync Scroll on ${title}`,
    toastSyncScrollOffPeer: (by: string, title: string) => `${by} disabled Sync Scroll on ${title}`,
    toastShellApproved: (host: string) => `${host} approved your shared shell`,
    toastShellDenied: (host: string) => `${host} denied your shared shell`,
    toastFollowing: (name: string) => `Following ${name} · Scroll or press Esc to detach`,
    toastSyncPending: "Sync pending — changes queued",
    toastRoomSaveFailed: "Room save failed — retry when connected",
    toastSavedAll: "Saved room and local files",
    toastSavedPartial: "Room saved — some local files need attention",
    toastOfflineCacheFailed: "Cache full — save a copy before leaving",
    toastOfflineDraftSaved: "Offline draft saved in browser",
    toastCannotReadFile: (p: string) => `Could not read ${p}`,
    toastStartBackendForPty: "Start local backend first to open a terminal",
    toastKilledShells: (n: number) => `Stopped ${n} local shared shell${n === 1 ? "" : "s"}`,
    toastNoLocalShells: "No local shared shells running",
    toastSentHostShellReq: "Requested @host shared shell",
    toastConnectBackendFirst: "Connect to backend first",
    toastJumpedTo: (x: number, y: number) => `Jumped to (${x}, ${y})`,
    toastDetachedFollow: "Detached from follow mode",
    toastFontSize: (px: number) => `Font size: ${px}px`,
    toastAutoSaveOn: "Auto-save enabled",
    toastAutoSaveOff: "Manual save mode",
    toastPeerConnected: (addr: string) => `Connected to ${addr}`,
    toastPeerConnectFailed: (addr: string) => `Failed to connect to ${addr}`,
    toastAuthorizedShell: (name: string) => `Allowed ${name}'s shared shell`,
    toastDeniedShell: (name: string) => `Denied ${name}'s shared shell`,
    toastSavedImage: (name: string) => `Saved ${name}`,
    toastCommentAdded: "Comment added",
    toastCommentFailed: "Delivery unconfirmed. Your draft is still here. Check the thread before retrying.",
    toastCommentStatusFailed: "Comment update unconfirmed. Check your connection and try again.",
    toastSyncScrollOn: (title: string) => `Sync Scroll ON · ${title}`,
    toastSyncScrollOff: (title: string) => `Sync Scroll OFF · ${title}`,
    toastScrolledTo: (label: string) => `Scrolled to ${label}`,
    toastTermInputFailed: "Terminal input failed — check host connection",
    toastAlignedTables: "Aligned Markdown tables",
    toastPinnedLines: (a: number, b: number) => `Pinned L${a}–L${b}`,
    toastJumpedToPeer: (name: string) => `Jumped to ${name}`,
    toastThemeLight: "Switched to light mode",
    toastThemeDark: "Switched to dark mode",
  },
};

export type Translations = (typeof translations)[Locale];

interface I18nContextValue {
  locale: Locale;
  setLocale: (next: Locale) => void;
  toggleLocale: () => void;
  t: Translations;
}

const I18nContext = createContext<I18nContextValue | null>(null);

interface I18nProviderProps {
  children: React.ReactNode;
  initialLocale?: Locale;
  overrides?: Partial<Translations>;
}

export function I18nProvider({ children, initialLocale, overrides }: I18nProviderProps) {
  const [locale, setLocaleState] = useState<Locale>(initialLocale ?? detectInitialLocale);

  useEffect(() => {
    document.documentElement.lang = locale === "zh" ? "zh-CN" : "en";
    if (initialLocale) return;
    try {
      window.localStorage.setItem(LOCALE_STORAGE_KEY, locale);
    } catch {
      // Ignore storage access errors
    }
  }, [locale, initialLocale]);

  const value = useMemo<I18nContextValue>(
    () => ({
      locale,
      setLocale: setLocaleState,
      toggleLocale: () => setLocaleState((prev) => (prev === "zh" ? "en" : "zh")),
      t: overrides ? { ...translations[locale], ...overrides } : translations[locale],
    }),
    [locale, overrides]
  );

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>;
}

export function useI18n(): I18nContextValue {
  const ctx = useContext(I18nContext);
  if (!ctx) throw new Error("useI18n must be used within I18nProvider");
  return ctx;
}
