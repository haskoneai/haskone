import { Landing, landingMetadata } from "@/views/Landing";

export const metadata = landingMetadata("ru");

export default function Page() {
  return <Landing lang="ru" />;
}
