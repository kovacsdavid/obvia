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

import {
    Popover,
    PopoverContent,
    PopoverTrigger,
} from "@/components/ui/popover.tsx";
import { Button, Input, Label } from "@/components/ui";
import { DeleteConfirmation } from "@/components/ui/delete-confirmation";
import {
    Eye,
    Funnel,
    MoreHorizontal,
    Pencil,
    Plus,
    Trash,
    Printer,
} from "lucide-react";
import {
    SortableTableHead,
    Table,
    TableBody,
    TableCell,
    TableHead,
    TableHeader,
    TableRow,
} from "@/components/ui/table.tsx";
import { Link } from "react-router";
import { useAppDispatch } from "@/store/hooks.ts";
import React, { useCallback, useEffect } from "react";
import { useDataDisplayCommon } from "@/hooks/use_data_display_common.ts";
import { Paginator } from "@/components/ui/pagination.tsx";
import {
    deleteItem,
    list,
    print,
} from "@/components/modules/taxes/lib/slice.ts";
import { type TaxFullList } from "@/components/modules/taxes/lib/interface.ts";
import {
    formatDateLocal,
    openPopup,
    updateWindowWithPdfData,
} from "@/lib/utils.ts";
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from "@/components/ui/dropdown-menu.tsx";
import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
} from "@/components/ui/card.tsx";
import { handleApiResult } from "@/lib/api/handleApiResult";
import type { GetQuery } from "@/lib/get_query";
import Status from "./Status";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import TaxCategory from "@/components/modules/taxes/Category";
import { ButtonGroup } from "@/components/ui/button-group";

export default function List() {
    const dispatch = useAppDispatch();
    const [data, setData] = React.useState<TaxFullList>([]);
    const updateSpecialQueryParams = useCallback((parsedQuery: GetQuery) => {
        console.log(parsedQuery);
    }, []);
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
        filterSelect,
        totalPages,
        filterValue,
        setFilterValue,
    } = useDataDisplayCommon({ updateSpecialQueryParams });

    const refresh = useCallback(() => {
        dispatch(list({ query: rawQuery }))
            .unwrap()
            .then((result) => {
                handleApiResult(result, {
                    onSuccess: ({ data, meta }) => {
                        if (meta) {
                            setPage(meta.page);
                            setLimit(meta.limit);
                            setTotal(meta.total);
                        }
                        if (data) setData(data);
                    },
                });
            })
            .catch(() => undefined);
    }, [dispatch, rawQuery, setLimit, setPage, setTotal]);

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

    useEffect(() => {
        refresh();
    }, [refresh]);

    return (
        <>
            <Card>
                <CardHeader>
                    <CardTitle>Adók</CardTitle>
                </CardHeader>
                <CardContent>
                    <ButtonGroup
                        orientation="responsive"
                        className="ml-auto mb-5"
                    >
                        <Popover>
                            <PopoverTrigger asChild>
                                <Button variant="outline">
                                    Szűrő <Funnel />
                                </Button>
                            </PopoverTrigger>
                            <PopoverContent className="w-80">
                                <div className="grid gap-4">
                                    <div className="space-y-2">
                                        <h4 className="leading-none font-medium">
                                            Szűrő
                                        </h4>
                                        <p className="text-muted-foreground text-sm">
                                            Szűkítsd a találatok listáját
                                            szűrőfeltételekkel!
                                        </p>
                                    </div>
                                    <div className="grid gap-2">
                                        <div className="grid grid-cols-3 items-center gap-4">
                                            <Label htmlFor="description">
                                                Leírás
                                            </Label>
                                            <Input
                                                id="description"
                                                value={filterValue}
                                                onChange={(e) =>
                                                    setFilterValue(
                                                        e.target.value,
                                                    )
                                                }
                                                onBlur={(e) =>
                                                    filterSelect(
                                                        "description",
                                                        e.target.value,
                                                    )
                                                }
                                                className="col-span-2 h-8"
                                            />
                                        </div>
                                    </div>
                                </div>
                            </PopoverContent>
                        </Popover>
                        <Button
                            style={{ color: "green" }}
                            variant="outline"
                            asChild
                        >
                            <Link to={"/ado/letrehozas"}>
                                Új <Plus color="green" />
                            </Link>
                        </Button>
                    </ButtonGroup>
                    <Table>
                        <TableHeader>
                            <TableRow>
                                <TableHead />
                                <SortableTableHead
                                    field="rate"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Adókulcs (%)
                                </SortableTableHead>
                                <SortableTableHead
                                    field="description"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Leírás
                                </SortableTableHead>
                                <SortableTableHead
                                    field="country"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Ország
                                </SortableTableHead>
                                <SortableTableHead
                                    field="tax_category"
                                    orderBy={orderBy}
                                    order={order}
                                    onOrderSelect={orderSelect}
                                >
                                    Adó kategória
                                </SortableTableHead>
                                <TableHead>Jogi szöveg</TableHead>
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
                                    Frissítve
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
                                                            to={`/ado/reszletek/${item.id}`}
                                                        >
                                                            <DropdownMenuItem>
                                                                <Eye />{" "}
                                                                Részletek
                                                            </DropdownMenuItem>
                                                        </Link>
                                                        <Link
                                                            to={`/ado/modositas/${item.id}`}
                                                        >
                                                            <DropdownMenuItem>
                                                                <Pencil />{" "}
                                                                Szerkesztés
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
                                    <TableCell>{item.rate}</TableCell>
                                    <TableCell>{item.description}</TableCell>
                                    <TableCell>{item.country.name}</TableCell>
                                    <TableCell>
                                        <TaxCategory
                                            taxCategory={item.tax_category}
                                        />
                                    </TableCell>
                                    <TableCell>{item.legal_text}</TableCell>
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
