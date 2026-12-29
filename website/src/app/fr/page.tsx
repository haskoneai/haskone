import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("fr");

export default function Page() {
  return <Landing lang="fr" />;
}
