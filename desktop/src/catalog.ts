import type { Product } from "./checkout";
export const categories = ["全部", "咖啡", "茶飲", "輕食", "甜點"] as const;
export type CatalogProduct = Product & { category: string };
// 商品實拍照片放在 public/products/<商品 id>.webp；授權見 docs/photo-credits.md。
export const productPhoto = (id: string) => `/products/${id}.webp`;
export const products: CatalogProduct[] = [
  { id: "coffee", name: "美式咖啡", price: 65, category: "咖啡" },
  { id: "latte", name: "拿鐵", price: 75, category: "咖啡" },
  { id: "cappuccino", name: "卡布奇諾", price: 85, category: "咖啡" },
  { id: "mocha", name: "摩卡", price: 90, category: "咖啡" },
  { id: "espresso", name: "濃縮咖啡", price: 55, category: "咖啡" },
  { id: "tea", name: "紅茶", price: 35, category: "茶飲" },
  { id: "oolong", name: "烏龍茶", price: 45, category: "茶飲" },
  { id: "milk-tea", name: "鮮奶茶", price: 60, category: "茶飲" },
  { id: "green-tea", name: "茉莉綠茶", price: 40, category: "茶飲" },
  { id: "lemon-tea", name: "檸檬紅茶", price: 55, category: "茶飲" },
  { id: "sandwich", name: "燻雞三明治", price: 80, category: "輕食" },
  { id: "egg-sand", name: "雞蛋三明治", price: 70, category: "輕食" },
  { id: "croissant", name: "奶油可頌", price: 65, category: "輕食" },
  { id: "bagel", name: "芝麻貝果", price: 60, category: "輕食" },
  { id: "salad", name: "田園沙拉", price: 95, category: "輕食" },
  { id: "lemon-tart", name: "檸檬塔", price: 70, category: "甜點" },
  { id: "cake", name: "草莓蛋糕", price: 95, category: "甜點" },
  { id: "choco-cake", name: "巧克力蛋糕", price: 100, category: "甜點" },
  { id: "cookie", name: "燕麥餅乾", price: 45, category: "甜點" },
  { id: "pudding", name: "焦糖布丁", price: 60, category: "甜點" },
];
