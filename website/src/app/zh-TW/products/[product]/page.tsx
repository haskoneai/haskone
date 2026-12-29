import { productIds, type ProductId } from "@/lib/products";
import { ProductPage, productMetadata } from "@/views/Products";
import "@/styles/pages-route.css";

interface Props {
  params: Promise<{ product: string }>;
}

export const dynamicParams = false;
export const generateStaticParams = () => productIds.map((product) => ({ product }));

export async function generateMetadata({ params }: Props) {
  return productMetadata("zh-TW", (await params).product as ProductId);
}

export default async function Page({ params }: Props) {
  return <ProductPage lang="zh-TW" id={(await params).product as ProductId} />;
}
