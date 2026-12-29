import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("ja");

export default function Page() {
  return <Landing lang="ja" />;
}
