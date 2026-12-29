import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("ko");

export default function Page() {
  return <Landing lang="ko" />;
}
