/* Apply persisted appearance before painting; storage may be unavailable. */
(() => {
 try { const t=localStorage.getItem('infinite-theme'); if(t==='light'||t==='dark') document.documentElement.dataset.theme=t; } catch {}
})();
