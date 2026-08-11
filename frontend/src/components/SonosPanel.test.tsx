import { render, screen } from "@testing-library/react";
import { MemoryRouter } from "react-router-dom";
import { describe, expect, it, vi } from "vitest";
import { useHomeShellQuery } from "../queries/useHomeShellQuery";
import { useSonosFavoritesQuery } from "../queries/useSonosFavoritesQuery";
import { useSonosOverviewQuery } from "../queries/useSonosOverviewQuery";
import SonosPanel from "./SonosPanel";

vi.mock("../queries/useHomeShellQuery", () => ({ useHomeShellQuery: vi.fn() }));
vi.mock("../queries/useSonosFavoritesQuery", () => ({ useSonosFavoritesQuery: vi.fn() }));
vi.mock("../queries/useSonosOverviewQuery", () => ({ useSonosOverviewQuery: vi.fn() }));
vi.mock("./SonosFavorites", () => ({ default: () => <div>Favourites surface</div> }));
vi.mock("./SonosGroupCard", () => ({ default: ({ group }: { group: { name: string } }) => <div>Group {group.name}</div> }));
vi.mock("./SonosAlarms", () => ({ default: () => <div>Alarms surface</div> }));

describe("SonosPanel", () => {
  it("renders complete whole-home surfaces from backend state", () => {
    vi.mocked(useSonosOverviewQuery).mockReturnValue({ isPending: false, isError: false, data: { status: "connected", event_subscriptions: 7, groups: [{ id: "g", name: "Downstairs", coordinator_id: "sonos:A", member_ids: ["sonos:A"] }], players: [{ id: "sonos:A", name: "Lounge", model: null, software_version: null, group_id: "g", coordinator: true, satellites: [] }], alarms: [] } } as unknown as ReturnType<typeof useSonosOverviewQuery>);
    vi.mocked(useSonosFavoritesQuery).mockReturnValue({ data: [], isPending: false, isError: false } as unknown as ReturnType<typeof useSonosFavoritesQuery>);
    vi.mocked(useHomeShellQuery).mockReturnValue({ data: undefined, isPending: false, isError: false } as unknown as ReturnType<typeof useHomeShellQuery>);
    render(<MemoryRouter><SonosPanel /></MemoryRouter>);

    expect(screen.getByText("All connected")).toBeInTheDocument();
    expect(screen.getByText("7 live subscriptions · poll recovery")).toBeInTheDocument();
    expect(screen.getByText("Group Downstairs")).toBeInTheDocument();
    expect(screen.getByText("Alarms surface")).toBeInTheDocument();
  });

  it("offers configuration when native Sonos is disabled", () => {
    vi.mocked(useSonosOverviewQuery).mockReturnValue({ isPending: false, isError: false, data: { status: "disabled", event_subscriptions: 0, groups: [], players: [], alarms: [] } } as unknown as ReturnType<typeof useSonosOverviewQuery>);
    vi.mocked(useSonosFavoritesQuery).mockReturnValue({ data: undefined, isPending: false, isError: false } as unknown as ReturnType<typeof useSonosFavoritesQuery>);
    vi.mocked(useHomeShellQuery).mockReturnValue({ data: undefined, isPending: false, isError: false } as unknown as ReturnType<typeof useHomeShellQuery>);
    render(<MemoryRouter><SonosPanel /></MemoryRouter>);
    expect(screen.getByRole("link", { name: "Open integration settings" })).toHaveAttribute("href", "/settings");
  });
});
