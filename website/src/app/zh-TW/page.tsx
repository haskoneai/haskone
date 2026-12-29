import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("zh-TW");

export default function Page() {
  return <Landing lang="zh-TW" />;
}
