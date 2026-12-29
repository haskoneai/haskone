import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("uk");

export default function Page() {
  return <Landing lang="uk" />;
}
