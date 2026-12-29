import { ProductIndex, productsMetadata } from "@/views/Products";
import "@/styles/pages-route.css";

export const metadata = productsMetadata("zh-TW");

export default function Page() {
  return <ProductIndex lang="zh-TW" />;
}
