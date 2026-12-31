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

import { NavLink, Link, useParams } from "react-router";
import React, { useEffect } from "react";
import { useAppDispatch } from "@/store/hooks.ts";
import { get_full } from "@/components/modules/inventory/lib/slice.ts";
import {
    Table,
    TableBody,
    TableCell,
    TableRow,
} from "@/components/ui/table.tsx";
import {
    Card,
    CardContent,
    CardHeader,
    CardTitle,
} from "@/components/ui/card.tsx";
import { Button } from "@/components/ui";
import {
    formatDateLocal,
    openPopup,
    updateWindowWithPdfData,
} from "@/lib/utils.ts";
import type { InventoryFull } from "@/components/modules/inventory/lib/interface.ts";
import { useNavigate } from "react-router";
import { handleApiResult } from "@/lib/api/handleApiResult";
import { Link as LinkIcon, Pencil, Printer, Trash } from "lucide-react";
import ActivityFeed from "@/components/modules/activity_feed/ActivityFeed";
import Status from "./Status";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import { ButtonGroup } from "@/components/ui/button-group";
import { ActionTooltip } from "@/components/ui/action-tooltip";
import { DeleteConfirmation } from "@/components/ui/delete-confirmation";
import { deleteItem, print } from "@/components/modules/inventory/lib/slice.ts";
import InventoryMovementsList from "@/components/modules/inventory_movements/List";
import InventoryReservationsList from "@/components/modules/inventory_reservations/List";

export default function View() {
    const [data, setData] = React.useState<InventoryFull | null>(null);
    const dispatch = useAppDispatch();
    const params = useParams();
    const navigate = useNavigate();
    const { claims } = useAuth();

    useEffect(() => {
        if (typeof params["id"] === "string") {
            dispatch(get_full({ uuid: params["id"] })).then((response) => {
                if (get_full.fulfilled.match(response)) {
                    handleApiResult(response.payload, {
                        onSuccess: ({ data }) => {
                            if (data) setData(data);
                        },
                    });
                }
            });
        }
    }, [dispatch, params]);

    const handleDelete = (id: string) => {
        dispatch(deleteItem({ uuid: id })).then((response) => {
            if (deleteItem.fulfilled.match(response)) {
                handleApiResult(response.payload, {
                    onSuccess: () => {
                        navigate("/raktarkeszlet/lista");
                    },
                });
            }
        });
    };

    const handlePrint = async (id: string) => {
        const handler = openPopup();

        if (!handler) {
            return;
        }

        try {
            const response = await dispatch(print({ uuid: id }));
            if (
                !print.fulfilled.match(response) ||
                response.payload.kind !== "success" ||
                !response.payload.data
            ) {
                handler.close();
                return;
            }
            updateWindowWithPdfData(handler, response.payload.data);
        } catch {
            handler.close();
        }
    };

    return (
        <>
            {data !== null ? (
                <>
                    <Card className={"mx-auto"}>
                        <CardHeader>
                            <CardTitle>Raktárkészlet</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <ButtonGroup className="mb-8 ml-auto">
                                <ActionTooltip label="Módosítás">
                                    <Button
                                        variant={"secondary"}
                                        asChild
                                        size={"sm"}
                                    >
                                        <Link
                                            to={`/raktarkeszlet/modositas/${data.id}`}
                                        >
                                            <Pencil />
                                        </Link>
                                    </Button>
                                </ActionTooltip>
                                <ActionTooltip label="Nyomtatás">
                                    <Button
                                        size={"sm"}
                                        variant={"secondary"}
                                        onClick={() => handlePrint(data.id)}
                                    >
                                        <Printer />
                                    </Button>
                                </ActionTooltip>
                                <DeleteConfirmation
                                    onConfirm={() => handleDelete(data.id)}
                                >
                                    {(requestDelete) => (
                                        <ActionTooltip label="Törlés">
                                            <Button
                                                size={"sm"}
                                                variant={"destructive"}
                                                onClick={requestDelete}
                                            >
                                                <Trash />
                                            </Button>
                                        </ActionTooltip>
                                    )}
                                </DeleteConfirmation>
                            </ButtonGroup>
                            <Table>
                                <TableBody>
                                    <TableRow>
                                        <TableCell>Azonosító</TableCell>
                                        <TableCell>{data.id}</TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Termék</TableCell>
                                        <TableCell>
                                            <NavLink
                                                to={`/termek/reszletek/${data.product.id}`}
                                            >
                                                {data.product.name}{" "}
                                                <LinkIcon
                                                    size={15}
                                                    className="inline"
                                                />
                                            </NavLink>
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Raktár</TableCell>
                                        <TableCell>
                                            <NavLink
                                                to={`/raktar/reszletek/${data.warehouse.id}`}
                                            >
                                                {data.warehouse.name}{" "}
                                                <LinkIcon
                                                    size={15}
                                                    className="inline"
                                                />
                                            </NavLink>
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Készlet (raktáron)
                                        </TableCell>
                                        <TableCell>
                                            {data.quantity_on_hand}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Foglalt</TableCell>
                                        <TableCell>
                                            {data.quantity_reserved}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Rendelkezésre álló
                                        </TableCell>
                                        <TableCell>
                                            {data.quantity_available}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Minimum készlet</TableCell>
                                        <TableCell>
                                            {data.minimum_stock ?? "-"}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Maximum készlet</TableCell>
                                        <TableCell>
                                            {data.maximum_stock ?? "-"}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Státusz</TableCell>
                                        <TableCell>
                                            <Status status={data.status} />
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Pénznem</TableCell>
                                        <TableCell>
                                            {data.currency.code}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Létrehozta</TableCell>
                                        <TableCell>
                                            {getUserDisplayName(
                                                data.created_by,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Létrehozva</TableCell>
                                        <TableCell>
                                            {formatDateLocal(
                                                data.created_at,
                                                claims?.loc,
                                                claims?.tz,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Frissítve</TableCell>
                                        <TableCell>
                                            {formatDateLocal(
                                                data.updated_at,
                                                claims?.loc,
                                                claims?.tz,
                                            )}
                                        </TableCell>
                                    </TableRow>
                                </TableBody>
                            </Table>
                            <div className="mt-8 text-right">
                                <Button
                                    className="mr-3"
                                    type="submit"
                                    variant="outline"
                                    onClick={() => navigate(-1)}
                                >
                                    Vissza
                                </Button>
                            </div>
                        </CardContent>
                    </Card>
                    <div className="mt-5">
                        <InventoryMovementsList
                            referenceType={"inventory"}
                            referenceId={data.id}
                        />
                    </div>
                    <div className="mt-5">
                        <InventoryReservationsList
                            referenceType={"inventory"}
                            referenceId={data.id}
                        />
                    </div>
                    <ActivityFeed
                        resourceId={data.id}
                        resourceType="inventory"
                    />
                </>
            ) : null}
        </>
    );
}
