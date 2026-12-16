<script setup lang="ts">
import { Archive, LayoutGrid, ReceiptText, Banknote, Check, Clock, CreditCard, Plus, Smartphone, Wifi, WifiOff } from "@lucide/vue";
import {ref} from 'vue';
import UiButton from './UiButton.vue';
import UiInput from './UiInput.vue';
import UiBadge from './UiBadge.vue';
import UiPanel from './UiPanel.vue';
import UiNavigation from './UiNavigation.vue';
import UiTopbar from './UiTopbar.vue';
import UiAlert from './UiAlert.vue';
import UiState from './UiState.vue';
import UiDialog from './UiDialog.vue';
import '../../styles/tokens.css';
import '../../styles/ui.css';
const navigationSelected=ref('checkout');
const selected=ref('cash'), value=ref(''), opened=ref(false), theme=ref('light');
const items=[{id:'cash',label:'現金',icon:Banknote},{id:'card',label:'信用卡',icon:CreditCard},{id:'mobile',label:'行動支付',icon:Smartphone,disabled:true}];
const navigationItems=[{id:'checkout',label:'收銀',icon:LayoutGrid},{id:'history',label:'交易紀錄',icon:ReceiptText},{id:'backup',label:'備份還原',icon:Archive}];
const states=['一般','hover','focus','disabled','載入中'] as const;
const kinds=['empty','loading','offline','404','500'] as const;
function openDialog(mode:string){theme.value=mode;opened.value=true;}
</script>
<template>
<main class="ac-kit"><h1>POS-S055 基礎元件展示</h1><p>hover／focus 樣本固定呈現，亦可實際使用滑鼠與 Tab 操作。非互動元件沒有停用與焦點狀態。</p>
<div class="ac-kit-grid"><section v-for="mode in ['light','dark']" :key="mode" :data-theme="mode" class="ac-kit">
<h2>{{ mode==='light' ? '淺色' : '深色' }}</h2>
<UiTopbar><strong>PocketPOS</strong><UiBadge tone="success"><Wifi :stroke-width="1.8" aria-hidden="true" /> 連線中</UiBadge></UiTopbar>
<UiPanel><h3>按鈕、圖示與數字鍵</h3>
<div v-for="variant in (['primary','secondary','icon','key'] as const)" :key="variant"><h4>{{variant}}</h4><div class="ac-kit-row"><div v-for="state in states" :key="state"><small>{{state}}</small><br><UiButton :variant="variant" :payment="variant==='primary'" :label="variant==='icon' ? '新增商品' : undefined" :class="{'ac-demo-hover':state==='hover','ac-demo-focus':state==='focus'}" :disabled="state==='disabled'" :loading="state==='載入中'"><Plus :stroke-width="1.8" aria-hidden="true" v-if="variant==='icon'"/><template v-else>{{variant==='key' ? '7' : '收款'}}</template></UiButton></div></div></div>
<div class="ac-kit-row"><UiButton v-for="state in states" :key="state" variant="key" pin :disabled="state==='disabled'" :loading="state==='載入中'" :class="{'ac-demo-hover':state==='hover','ac-demo-focus':state==='focus'}" :label="'PIN 數字 7 '+state">7</UiButton><span>PIN 放大數字鍵</span></div><h3>輸入框</h3><div v-for="state in [...states,'錯誤']" :key="state" class="ac-kit-row"><UiInput :id="mode+'-'+state" v-model="value" :label="state" placeholder="輸入金額" :class="{'ac-demo-hover':state==='hover','ac-demo-focus-field':state==='focus'}" :disabled="state==='disabled'||state==='載入中'" :error="state==='錯誤' ? '請輸入整數金額' : undefined" :aria-busy="state==='載入中' || undefined" /></div>
</UiPanel>
<UiPanel><h3>分頁、側欄、手機導覽</h3><div v-for="variant in (['tabs','sidebar','bottom'] as const)" :key="variant" class="ac-kit-row"><div v-for="state in states" :key="state"><small>{{state}}</small><UiNavigation :model-value="variant==='tabs' ? selected : navigationSelected" @update:model-value="variant==='tabs' ? selected=$event : navigationSelected=$event" :items="(variant==='tabs' ? items : navigationItems).map(item=>({...item,disabled:state==='disabled'||('disabled' in item && item.disabled===true)}))" :variant="variant" :label="variant+' '+state" :loading="state==='載入中'" :class="{'ac-demo-hover-nav':state==='hover','ac-demo-focus-nav':state==='focus'}" /></div></div><p>可用 Tab 移動與 Enter／空白鍵選擇；行動支付為停用樣本。</p></UiPanel>
<UiPanel><h3>標籤、提示列</h3><div class="ac-kit-row"><UiBadge>一般</UiBadge><UiBadge tone="success"><Check :stroke-width="1.8" aria-hidden="true" /> 已同步</UiBadge><UiBadge tone="warning"><Clock :stroke-width="1.8" aria-hidden="true" /> 待同步</UiBadge><UiBadge tone="danger"><WifiOff :stroke-width="1.8" aria-hidden="true" /> 離線</UiBadge></div><UiAlert tone="warning">離線中，請保留此頁。</UiAlert><UiAlert tone="danger">儲存失敗，請重試。</UiAlert><UiAlert tone="info">交易僅儲存在此裝置。</UiAlert></UiPanel>
<UiPanel><h3>對話框</h3><UiButton @click="openDialog(mode)">開啟對話框</UiButton><p>原生模態對話框：Esc 關閉、焦點限制在彈窗內，關閉後返回觸發按鈕。</p></UiPanel>
<UiPanel><h3>狀態頁</h3><UiState v-for="kind in kinds" :key="kind" :kind="kind" :title="{empty:'尚無交易',loading:'載入中',offline:'目前離線','404':'找不到頁面','500':'服務暫時無法使用'}[kind]" description="這是展示狀態，操作不會變更交易資料。" action="重新整理展示"><template #action><div class="ac-kit-row"><UiButton v-for="state in states" :key="state" :disabled="state==='disabled'" :loading="state==='載入中'||kind==='loading'" :class="{'ac-demo-hover':state==='hover','ac-demo-focus':state==='focus'}">{{state}}</UiButton></div></template></UiState></UiPanel>
</section></div>
<UiDialog :open="opened" title="確認操作" :data-theme="theme" @close="opened=false"><p>這是基礎對話框，不會送出交易。</p><div class="ac-kit-row"><UiButton variant="secondary" @click="opened=false">取消</UiButton><UiButton @click="opened=false">確認</UiButton><UiButton v-for="state in states" :key="state" :disabled="state==='disabled'" :loading="state==='載入中'" :class="{'ac-demo-hover':state==='hover','ac-demo-focus':state==='focus'}">{{state}}</UiButton></div><UiAlert tone="danger">錯誤狀態範例</UiAlert></UiDialog>
</main>
</template>
