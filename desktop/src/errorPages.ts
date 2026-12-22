/** 錯誤頁只呈現前端已知狀態，不推測維護排程或資料保存結果。 */
export type ErrorKind = '404' | '500' | '403' | 'maintenance';
export const errorPages = {
  '404': { title: '找不到這個頁面', description: '網址可能打錯，或這個頁面已經不存在。' },
  '500': { title: '系統暫時出了點問題', description: '伺服器回應錯誤，目前無法確認登入狀態，請稍後重試。' },
  '403': { title: '你沒有這個頁面的存取權限', description: '伺服器拒絕了這次存取。請聯絡店長確認權限後重試。' },
  maintenance: { title: '系統維護中', description: '服務暫時停止，請稍後重新整理。' },
} satisfies Record<ErrorKind, { title: string; description: string }>;
/** /customer-display 是客顯頁（POS-S049）；/index.html 供靜態檔與桌面版入口。 */
const appPaths = ['/', '/index.html', '/login', '/customer-display'];
/** 結尾多一個斜線視為同一頁；客顯若沒有比照處理，會在面向顧客的螢幕開出收銀台。 */
export const withoutTrailingSlash = (path: string) => path.replace(/(.)\/+$/, '$1');
export function pageForPath(path: string): 'app' | '404' {
  return appPaths.includes(withoutTrailingSlash(path)) ? 'app' : '404';
}
