import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("de");

export default function Page() {
  return <Landing lang="de" />;
}
