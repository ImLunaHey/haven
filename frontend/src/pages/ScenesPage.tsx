import type { AppData } from "../appTypes";
import Page from "../components/Page";
import SceneManager from "../components/SceneManager";

export default function ScenesPage({ data }: { data: AppData }) {
  return <Page title="Scenes" sub="Coordinated states for the moments that matter"><SceneManager data={data} /></Page>;
}
