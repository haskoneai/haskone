import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("es");

export default function Page() {
  return <Landing lang="es" />;
}
