/*
 * This file is part of the Obvia ERP.
 *
 * Copyright (C) 2025 Kovács Dávid <kapcsolat@kovacsdavid.dev>
 *
 * This program is free software: you can redistribute it and/or modify
 * it under the terms of the GNU Affero General Public License as published
 * by the Free Software Foundation, either version 3 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
 * GNU Affero General Public License for more details.
 *
 * You should have received a copy of the GNU Affero General Public License
 * along with this program.  If not, see <https://www.gnu.org/licenses/>.
 */

import { DeleteConfirmation } from "@/components/ui/delete-confirmation";
import React, { useCallback, useEffect } from "react";
import { useAppDispatch } from "@/store/hooks.ts";
import {
    deleteItem,
    list,
    print,
} from "@/components/modules/inventory_reservations/lib/slice.ts";
import type { InventoryReservationFullList } from "@/components/modules/inventory_reservations/lib/interface.ts";
import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
} from "@/components/ui/card.tsx";
import {
    SortableTableHead,
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from "@/components/ui/table.tsx";
import { Button } from "@/components/ui";
import { Paginator } from "@/components/ui/pagination.tsx";
import { useDataDisplayCommon } from "@/hooks/use_data_display_common.ts";
import { Eye, MoreHorizontal, Plus, Trash, Printer } from "lucide-react";
import {
    formatDateLocal,
    openPopup,
    updateWindowWithPdfData,
} from "@/lib/utils.ts";
import { Link } from "react-router";
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu.tsx";
import Status from "./Status";
import ReferenceType from "./ReferenceType";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import { ButtonGroup } from "@/components/ui/button-group";
import { handleApiResult } from "@/lib/api/handleApiResult";

interface ListProps {
    referenceType: "inventory";
    referenceId: string;
}

export default function InventoryReservationsList({
    referenceType,
    referenceId,
}: ListProps) {
    const dispatch = useAppDispatch();
    const [data, setData] = React.useState<InventoryReservationFullList>([]);
    const { claims } = useAuth();

    const {
        rawQuery,
        page,
        setPage,
        setLimit,
        setTotal,
        orderBy,
        order,
        paginatorSelect,
        orderSelect,
        totalPages,
    } = useDataDisplayCommon({ queryKey: "reservations_q" });

    const refresh = useCallback(() => {
        dispatch(list({ referenceType, referenceId, query: rawQuery }))
            .unwrap()
            .then((result) =>
                handleApiResult(result, {
                    onSuccess: ({ data, meta }) => {
                        if (meta) {
                            setPage(meta.page);
                            setLimit(meta.limit);
                            setTotal(meta.total);
                        }
                        if (data) setData(data);
                    },
                }),
            )
            .catch(() => undefined);
    }, [
        dispatch,
        rawQuery,
        setPage,
        setLimit,
        setTotal,
        referenceType,
        referenceId,
    ]);

    const handlePrint = async (id: string) => {
        const handler = openPopup();

        if (!handler) {
            return;
        }

        try {
            const result = await dispatch(print({ uuid: id })).unwrap();
            if (result.kind !== "success" || result.data === null) {
                handler.close();
                return;
            }
            updateWindowWithPdfData(handler, result.data);
        } catch {
            handler.close();
        }
    };

    const handleDelete = (id: string) => {
        dispatch(deleteItem({ uuid: id }))
            .unwrap()
            .then((result) => handleApiResult(result, { onSuccess: refresh }))
            .catch(() => undefined);
    };

    const newLink = (): string => {
        switch (referenceType) {
            case "inventory":
                return `/raktarkeszlet/${referenceId}/raktarkeszlet-foglalas/letrehozas`;
            default:
                return "/raktarkeszlet-foglalas/letrehozas";
        }
    };

    useEffect(() => {
        refresh();
    }, [refresh]);

    return (
        <>
            <Card>
                <CardHeader>
                    <CardTitle>Készletfoglalások</CardTitle>
                </CardHeader>
                <CardContent>
                    <ButtonGroup
                        orientation="responsive"
                        className="ml-auto mb-5"
                    >
                        <Button
                            style={{ color: "green" }}
                            variant="outline"
                            asChild
                        >
                            <Link to={newLink()}>
                                Új <Plus color="green" />
                            </Link>
                        </Button>
                    </ButtonGroup>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead />
                                <SortableTableHead
                                    field="quantity"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Mennyiség
                                </SortableTableHead>
                                <SortableTableHead
                                    field="reference_type"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Hivatkozás típusa
                                </SortableTableHead>
                                <TableHead>Hivatkozás azonosító</TableHead>
                                <SortableTableHead
                                    field="reserved_until"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Lefoglalva eddig
                                </SortableTableHead>
                                <SortableTableHead
                                    field="status"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Státusz
                                </SortableTableHead>
                                <TableHead>Létrehozta</TableHead>
                                <SortableTableHead
                                    field="created_at"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Létrehozva
                                </SortableTableHead>
                                <SortableTableHead
                                    field="updated_at"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Módosítva
                                </SortableTableHead>
                            </TableRow>
                        </TableHeader>
                        <TableBody>
                            {data.map((item) => (
                                <TableRow key={item.id}>
                                    <TableCell>
                                        <DeleteConfirmation
                                            onConfirm={() =>
                                                handleDelete(item.id)
                                            }
                                        >
                                            {(requestDelete) => (
                                                <DropdownMenu>
                                                    <DropdownMenuTrigger
                                                        asChild
                                                    >
                                                        <Button
                                                            variant="ghost"
                                                            className="h-8 w-8 p-0"
                                                        >
                                                            <span className="sr-only">
                                                                Menü megnyitása
                                                            </span>
                                                            <MoreHorizontal />
                                                        </Button>
                                                    </DropdownMenuTrigger>
                                                    <DropdownMenuContent
                                                        side={"bottom"}
                                                        align="start"
                                                    >
                                                        <DropdownMenuLabel>
                                                            Műveletek
                                                        </DropdownMenuLabel>
                                                        <Link
                                                            to={`/raktarkeszlet-foglalas/reszletek/${item.id}`}
                                                        >
                                                            <DropdownMenuItem>
                                                                <Eye />{" "}
                                                                Részletek
                                                            </DropdownMenuItem>
                                                        </Link>
                                                        <DropdownMenuItem
                                                            className={
                                                                "cursor-pointer"
                                                            }
                                                            onClick={() =>
                                                                handlePrint(
                                                                    item.id,
                                                                )
                                                            }
                                                        >
                                                            <Printer />{" "}
                                                            Nyomtatás
                                                        </DropdownMenuItem>
                                                        <DropdownMenuSeparator />
                                                        <DropdownMenuItem
                                                            className={
                                                                "cursor-pointer"
                                                            }
                                                            onClick={() =>
                                                                requestDelete()
                                                            }
                                                        >
                                                            <Trash /> Törlés
                                                        </DropdownMenuItem>
                                                    </DropdownMenuContent>
                                                </DropdownMenu>
                                            )}
                                        </DeleteConfirmation>
                                    </TableCell>
                                    <TableCell>{item.quantity}</TableCell>
                                    <TableCell>
                                        <ReferenceType
                                            reference_type={
                                                item.reference_type ?? null
                                            }
                                        />
                                    </TableCell>
                                    <TableCell>
                                        {item.reference_id ?? "N/A"}
                                    </TableCell>
                                    <TableCell>
                                        {item.reserved_until
                                            ? formatDateLocal(
                                                  item.reserved_until,
                                                  claims?.loc,
                                                  claims?.tz,
                                              )
                                            : "N/A"}
                                    </TableCell>
                                    <TableCell>
                                        <Status status={item.status} />
                                    </TableCell>
                                    <TableCell>
                                        {getUserDisplayName(item.created_by)}
                                    </TableCell>
                                    <TableCell>
                                        {formatDateLocal(
                                            item.created_at,
                                            claims?.loc,
                                            claims?.tz,
                                        )}
                                    </TableCell>
                                    <TableCell>
                                        {formatDateLocal(
                                            item.updated_at,
                                            claims?.loc,
                                            claims?.tz,
                                        )}
                                    </TableCell>
                                </TableRow>
                            ))}
                        </TableBody>
                    </Table>
                    <Paginator
                        page={page}
                        totalPages={totalPages}
                        onPageChange={paginatorSelect}
                    />
                </CardContent>
            </Card>
        </>
    );
}
