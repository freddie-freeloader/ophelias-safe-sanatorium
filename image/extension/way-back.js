// Nobody on the ward should ever meet the browser's own error page: it knows no way to the emergency copy.
const STAFF_COMPUTER = 'http://localhost:8182/';

chrome.webNavigation.onErrorOccurred.addListener(({ frameId, tabId, url, error }) => {
  // Aborted: someone pressed another link meanwhile.
  if (frameId !== 0 || error === 'net::ERR_ABORTED') return;
  // The staff computer's own program is not there yet, just after the start or before the setup.
  const next = url.startsWith(STAFF_COMPUTER) ? chrome.runtime.getURL('waiting.html') : STAFF_COMPUTER;
  chrome.tabs.update(tabId, { url: next });
});

// The browser installs this a moment after its start, and may have met an error before.
chrome.runtime.onInstalled.addListener(async () => {
  const [tab] = await chrome.tabs.query({});
  if (tab) chrome.tabs.update(tab.id, { url: `${STAFF_COMPUTER}start` });
});

// One page at a time: a second window would lie hidden behind the first, still logged in.
chrome.tabs.onCreated.addListener(async (made) => {
  const tabs = await chrome.tabs.query({});
  if (tabs.some((it) => it.id !== made.id)) chrome.tabs.remove(made.id);
});
