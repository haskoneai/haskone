import { ProductIndex, productsMetadata } from "@/views/Products";
import "@/styles/pages-route.css";

export const metadata = productsMetadata("ru");

export default function Page() {
  return <ProductIndex lang="ru" />;
}
