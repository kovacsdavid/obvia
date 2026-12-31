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
import { NavLink } from "react-router";
import { useAppDispatch } from "@/store/hooks.ts";
import {
    deleteItem,
    list,
    print,
} from "@/components/modules/inventory_movements/lib/slice.ts";
import type {
    InventoryMovementFullList,
    PaginatedInventoryMovementFullListResponse,
} from "@/components/modules/inventory_movements/lib/interface.ts";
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
    formatNumber,
    openPopup,
    updateWindowWithPdfData,
} from "@/lib/utils.ts";
import { Link } from "react-router";
import { Link as LinkIcon } from "lucide-react";
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu.tsx";
import { handleApiResult } from "@/lib/api/handleApiResult";
import type { GetQuery } from "@/lib/get_query";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import MovementType from "@/components/modules/inventory_movements/MovementType";
import { ButtonGroup } from "@/components/ui/button-group";
import type { ApiResult } from "@/lib/api/types";

interface ListProps {
    title?: string;
    referenceType: "worksheets" | "inventory";
    referenceId: string;
}

export default function InventoryMovementsList({
    title = "Készletmozgatások",
    referenceType,
    referenceId,
}: ListProps) {
    const dispatch = useAppDispatch();
    const [data, setData] = React.useState<InventoryMovementFullList>([]);
    const { claims } = useAuth();

    const updateSpecialQueryParams = useCallback((parsedQuery: GetQuery) => {
        console.log(parsedQuery);
    }, []);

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
    } = useDataDisplayCommon({
        updateSpecialQueryParams,
        defaultOrderBy: "created_at",
        queryKey: "movements_q",
    });

    const refresh = useCallback(() => {
        const commonResultHandler = (
            result: ApiResult<PaginatedInventoryMovementFullListResponse>,
        ) => {
            handleApiResult(result, {
                onSuccess: ({ data, meta }) => {
                    if (data && meta) {
                        setPage(meta.page);
                        setLimit(meta.limit);
                        setTotal(meta.total);
                        setData(data);
                    }
                },
            });
        };
        dispatch(list({ referenceType, referenceId, query: rawQuery }))
            .unwrap()
            .then(commonResultHandler)
            .catch(() => undefined);
    }, [
        dispatch,
        rawQuery,
        setPage,
        setLimit,
        setTotal,
        referenceId,
        referenceType,
    ]);

    const handleDelete = (id: string) => {
        dispatch(deleteItem({ uuid: id }))
            .unwrap()
            .then((result) => {
                handleApiResult(result, { onSuccess: refresh });
            })
            .catch(() => undefined);
    };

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

    const newLink = (): string => {
        switch (referenceType) {
            case "worksheets":
                return `/munkalap/${referenceId}/raktarkeszlet-mozgas/letrehozas`;
            case "inventory":
                return `/raktarkeszlet/${referenceId}/raktarkeszlet-mozgas/letrehozas`;
            default:
                return "/raktarkeszlet-mozgas/letrehozas";
        }
    };

    useEffect(() => {
        refresh();
    }, [refresh]);

    return (
        <>
            <Card>
                <CardHeader>
                    <CardTitle>{title}</CardTitle>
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
                                    field="movement_type"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Típus
                                </SortableTableHead>
                                <SortableTableHead
                                    field="quantity"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Mennyiség
                                </SortableTableHead>
                                <SortableTableHead
                                    field="unit_price"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Egységár
                                </SortableTableHead>
                                <SortableTableHead
                                    field="total_price"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Összeg
                                </SortableTableHead>
                                <TableHead>Adó</TableHead>
                                <SortableTableHead
                                    field="movement_date"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Mozgás dátuma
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
                                                            to={`/raktarkeszlet-mozgas/reszletek/${item.id}`}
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
                                    <TableCell>
                                        <MovementType
                                            movementType={item.movement_type}
                                        />
                                    </TableCell>
                                    <TableCell>
                                        {parseFloat(item.quantity)
                                            ? Math.abs(
                                                  parseFloat(item.quantity),
                                              )
                                            : "N/A"}
                                    </TableCell>
                                    <TableCell>
                                        {item.unit_price
                                            ? formatNumber(item.unit_price)
                                            : "N/A"}
                                    </TableCell>
                                    <TableCell>
                                        {item.total_price
                                            ? formatNumber(item.total_price)
                                            : "N/A"}
                                    </TableCell>
                                    <TableCell>
                                        <NavLink
                                            to={`/ado/reszletek/${item.tax.id}`}
                                        >
                                            {item.tax.description}{" "}
                                            <LinkIcon
                                                size={15}
                                                className="inline"
                                            />
                                        </NavLink>
                                    </TableCell>
                                    <TableCell>
                                        {formatDateLocal(
                                            item.movement_date,
                                            claims?.loc,
                                            claims?.tz,
                                        )}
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
