import {
    cleanup,
    fireEvent,
    render,
    screen,
    waitFor,
} from "@testing-library/react";
import { MemoryRouter, useLocation } from "react-router";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { decode_url_encoded_get_query } from "@/lib/get_query";
import { useDataDisplayCommon } from "./use_data_display_common";
import TaskList from "@/components/modules/tasks/List";
import MovementList from "@/components/modules/inventory_movements/List";
import ReservationList from "@/components/modules/inventory_reservations/List";

const mocks = vi.hoisted(() => ({ dispatch: vi.fn() }));
vi.mock("@/store/hooks.ts", () => ({ useAppDispatch: () => mocks.dispatch }));
vi.mock("@/hooks/use_auth", () => ({ useAuth: () => ({ claims: null }) }));
vi.mock("@/components/modules/tasks/lib/slice.ts", () => ({
    list: (payload: unknown) => ({ kind: "tasks", payload }),
    deleteItem: vi.fn(),
    print: vi.fn(),
}));
vi.mock("@/components/modules/inventory_movements/lib/slice.ts", () => ({
    list: (payload: unknown) => ({ kind: "movements", payload }),
    deleteItem: vi.fn(),
    print: vi.fn(),
}));
vi.mock("@/components/modules/inventory_reservations/lib/slice.ts", () => ({
    list: (payload: unknown) => ({ kind: "reservations", payload }),
    deleteItem: vi.fn(),
    print: vi.fn(),
}));

function Location() {
    const location = useLocation();
    return <output data-testid="location">{location.search}</output>;
}

function QueryControls({ queryKey }: { queryKey: string }) {
    const { rawQuery, paginatorSelect, filterSelect } = useDataDisplayCommon({
        queryKey,
    });
    return (
        <div>
            <output data-testid={queryKey}>{rawQuery}</output>
            <button onClick={() => paginatorSelect(3)}>{queryKey} page</button>
            <button onClick={() => filterSelect("name", "example")}>
                {queryKey} filter
            </button>
        </div>
    );
}

describe("list query state", () => {
    beforeEach(() => {
        mocks.dispatch.mockReset();
        mocks.dispatch.mockReturnValue({
            unwrap: () =>
                Promise.resolve({
                    kind: "success",
                    data: { data: [], meta: { page: 1, limit: 25, total: 0 } },
                }),
        });
    });
    afterEach(cleanup);

    it("keeps pagination and filtering independent while preserving other parameters", () => {
        render(
            <MemoryRouter initialEntries={["/?other=kept"]}>
                <QueryControls queryKey="tasks_q" />
                <QueryControls queryKey="movements_q" />
                <Location />
            </MemoryRouter>,
        );
        fireEvent.click(screen.getByText("tasks_q page"));
        fireEvent.click(screen.getByText("movements_q filter"));

        const params = new URLSearchParams(
            screen.getByTestId("location").textContent,
        );
        expect(params.get("other")).toBe("kept");
        expect(
            decode_url_encoded_get_query(params.get("tasks_q")).paging,
        ).toEqual({
            page: 3,
            limit: 25,
        });
        expect(
            decode_url_encoded_get_query(params.get("movements_q")).filtering,
        ).toEqual({
            filter_by: "name",
            value: "example",
        });
        expect(
            decode_url_encoded_get_query(params.get("movements_q")).paging
                ?.page,
        ).toBeNull();
    });

    it("restores separate embedded queries and only refreshes the sorted list", async () => {
        render(
            <MemoryRouter
                initialEntries={[
                    "/?tasks_q=ordering%253Apriority-asc&movements_q=ordering%253Amovement_type-desc&reservations_q=ordering%253Astatus-asc",
                ]}
            >
                <TaskList worksheetId="worksheet-1" />
                <MovementList
                    referenceType="worksheets"
                    referenceId="worksheet-1"
                />
                <ReservationList
                    referenceType="inventory"
                    referenceId="inventory-1"
                />
                <Location />
            </MemoryRouter>,
        );
        await waitFor(() => expect(mocks.dispatch).toHaveBeenCalledTimes(3));
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "tasks",
            payload: {
                worksheetId: "worksheet-1",
                query: "ordering%3Apriority-asc",
            },
        });
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "movements",
            payload: {
                referenceType: "worksheets",
                referenceId: "worksheet-1",
                query: "ordering%3Amovement_type-desc",
            },
        });
        expect(mocks.dispatch).toHaveBeenCalledWith({
            kind: "reservations",
            payload: {
                referenceType: "inventory",
                referenceId: "inventory-1",
                query: "ordering%3Astatus-asc",
            },
        });

        mocks.dispatch.mockClear();
        fireEvent.click(screen.getByText("Prioritás"));
        await waitFor(() => expect(mocks.dispatch).toHaveBeenCalledTimes(1));
        expect(mocks.dispatch.mock.calls[0][0].kind).toBe("tasks");
        const params = new URLSearchParams(
            screen.getByTestId("location").textContent,
        );
        expect(
            decode_url_encoded_get_query(params.get("tasks_q")).ordering,
        ).toEqual({ order_by: "priority", order: "desc" });
        expect(
            decode_url_encoded_get_query(params.get("movements_q")).ordering
                ?.order_by,
        ).toBe("movement_type");
        expect(
            decode_url_encoded_get_query(params.get("reservations_q")).ordering
                ?.order_by,
        ).toBe("status");
    });

    it("continues to read and update q for standalone tasks", async () => {
        render(
            <MemoryRouter initialEntries={["/?q=ordering%253Apriority-asc"]}>
                <TaskList />
                <Location />
            </MemoryRouter>,
        );
        await waitFor(() =>
            expect(mocks.dispatch).toHaveBeenCalledWith({
                kind: "tasks",
                payload: {
                    worksheetId: undefined,
                    query: "ordering%3Apriority-asc",
                },
            }),
        );
        fireEvent.click(screen.getByText("Prioritás"));
        const params = new URLSearchParams(
            screen.getByTestId("location").textContent,
        );
        expect(decode_url_encoded_get_query(params.get("q")).ordering).toEqual({
            order_by: "priority",
            order: "desc",
        });
        expect(params.has("tasks_q")).toBe(false);
    });
});
