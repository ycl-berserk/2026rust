/** The SVG follows the embedding element's color scheme, including manual theme changes. */
export function TCanvasBrand({ collapseOnMobile = false }: { collapseOnMobile?: boolean }) {
  return (
    <span className="inline-flex shrink-0 items-center gap-2 font-semibold tracking-[-0.01em] text-slate-900 dark:text-slate-100">
      <img
        src="/tcanvas.svg"
        alt=""
        width={24}
        height={24}
        draggable={false}
        className="scheme-light dark:scheme-dark"
      />
      <span className={collapseOnMobile ? "sr-only sm:not-sr-only sm:text-[13px]" : undefined}>
        TCanvas
      </span>
    </span>
  );
}
