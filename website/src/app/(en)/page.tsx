import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("en");

export default function Page() {
  return <Landing lang="en" />;
}
