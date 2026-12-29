import { productIds, type ProductId } from "@/lib/products";
import { Changelog, changelogMetadata } from "@/views/Changelog";
import "@/styles/pages-route.css";

interface Props {
  params: Promise<{ product: string }>;
}

// The app's own changelog is /changelog/; the other products have theirs beside it.
export const dynamicParams = false;
export const generateStaticParams = () => productIds.filter((id) => id !== "haskone").map((product) => ({ product }));

export async function generateMetadata({ params }: Props) {
  return changelogMetadata("zh-TW", (await params).product as ProductId);
}

export default async function Page({ params }: Props) {
  return <Changelog lang="zh-TW" product={(await params).product as ProductId} />;
}
