/** Keep the phone's clock and battery readable on the colour behind them. */
export function statusBar(ink) {
  window.AndroidPhone?.darkStatusIcons(ink === "#000");
}
