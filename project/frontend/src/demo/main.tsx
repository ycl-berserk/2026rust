/// <reference types="vite/client" />
import { createRoot } from "react-dom/client";
import { ArrowLeft, ArrowCounterClockwise, CornersOut, ArrowUpRight } from "@phosphor-icons/react";
import App from "../App";
import { I18nProvider } from "../lib/i18n";
import { ThemeProvider } from "../lib/theme";
import { installLocalRoom } from "../lib/bridge";
import { Playground } from "./room";
import source from "../../../examples/denoise/v2/denoise.py?raw";
import "../index.css";
import "./demo.css";

const labels = {
  palettePlaceholder: "搜索命令，或输入 :new shell、:new text、:goto 0 0",
  cmdNewTerm: "新建模拟终端",
  cmdMountFile: "导入文件副本…",
  cmdMountHint: "仅在本页打开",
  catLocalSync: "文件",
  dockMountTitle: "导入文档、代码或图片的副本",
  saveAsScratchTitle: "下载副本",
  cmdKillShells: "关闭所有模拟终端",
  toastKilledShells: (count: number) => `已关闭 ${count} 个模拟终端`,
  toastNoLocalShells: "没有运行中的模拟终端",
};

const targets = [["notes", "笔记"], ["image", "图片"], ["code", "代码"], ["terminal", "终端"]];

function demoHeader(fit: () => void, focus: (id: string) => void) {
  return (
    <header className="demo-header">
      <div className="demo-bar">
        <a href="../" aria-label="返回 TCanvas 官网"><ArrowLeft weight="bold" />TCanvas</a>
        <span>单人体验 · 刷新还原</span>
      </div>
      <nav className="demo-bar" aria-label="定位到窗口">
        <button onClick={fit}><CornersOut weight="bold" />全览</button>
        {targets.map(([id, label]) => (
          <button key={id} onClick={() => focus(id)}>{label}</button>
        ))}
      </nav>
      <div className="demo-bar">
        <button onClick={() => {
          if (window.confirm("重置后，本页的编辑和标注都会清空。确定重置？")) window.location.reload();
        }}><ArrowCounterClockwise weight="bold" />重置</button>
        <a href="../#start">快速入门<ArrowUpRight weight="bold" /></a>
      </div>
    </header>
  );
}

installLocalRoom(new Playground(window.innerWidth, window.innerHeight, source));
createRoot(document.getElementById("root")!).render(
  <ThemeProvider>
    <I18nProvider initialLocale="zh" overrides={labels}>
      <App renderHeader={demoHeader} />
    </I18nProvider>
  </ThemeProvider>
);
