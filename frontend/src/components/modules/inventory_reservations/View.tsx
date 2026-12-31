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

import { NavLink, useParams } from "react-router";
import React, { useEffect } from "react";
import { useAppDispatch } from "@/store/hooks.ts";
import {
    deleteItem,
    get_full,
    print,
} from "@/components/modules/inventory_reservations/lib/slice.ts";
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
import type { InventoryReservationFull } from "@/components/modules/inventory_reservations/lib/interface.ts";
import { useNavigate } from "react-router";
import { Link as LinkIcon, Printer, Trash } from "lucide-react";
import ActivityFeed from "@/components/modules/activity_feed/ActivityFeed";
import Status from "./Status";
import ReferenceType from "./ReferenceType";
import ReferenceId from "./ReferenceId";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import { handleApiResult } from "@/lib/api/handleApiResult";
import { ButtonGroup } from "@/components/ui/button-group";
import { ActionTooltip } from "@/components/ui/action-tooltip";
import { DeleteConfirmation } from "@/components/ui/delete-confirmation";

export default function View() {
    const [data, setData] = React.useState<InventoryReservationFull | null>(
        null,
    );
    const dispatch = useAppDispatch();
    const params = useParams();
    const navigate = useNavigate();
    const { claims } = useAuth();

    useEffect(() => {
        if (typeof params["id"] === "string") {
            dispatch(get_full({ uuid: params["id"] }))
                .unwrap()
                .then((result) =>
                    handleApiResult(result, {
                        onSuccess: ({ data }) => {
                            if (data) setData(data);
                        },
                    }),
                )
                .catch(() => undefined);
        }
    }, [dispatch, params]);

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
            .then((result) =>
                handleApiResult(result, {
                    onSuccess: () => {
                        navigate(-1);
                    },
                }),
            )
            .catch(() => undefined);
    };

    return (
        <>
            {data !== null ? (
                <>
                    <Card className={"mx-auto"}>
                        <CardHeader>
                            <CardTitle>Készletfoglalás részletei</CardTitle>
                        </CardHeader>
                        <CardContent>
                            <ButtonGroup className="mb-8 ml-auto">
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
                                        <TableCell>Raktárkészlet</TableCell>
                                        <TableCell>
                                            <NavLink
                                                to={`/raktarkeszlet/reszletek/${data.inventory.id}`}
                                            >
                                                {data.inventory.id}{" "}
                                                <LinkIcon
                                                    size={15}
                                                    className="inline"
                                                />
                                            </NavLink>
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Mennyiség</TableCell>
                                        <TableCell>{data.quantity}</TableCell>
                                    </TableRow>
                                    {data.reference_type && (
                                        <TableRow>
                                            <TableCell>
                                                Hivatkozás típusa
                                            </TableCell>
                                            <TableCell>
                                                <ReferenceType
                                                    reference_type={
                                                        data.reference_type ??
                                                        null
                                                    }
                                                />
                                            </TableCell>
                                        </TableRow>
                                    )}
                                    {data.reference_id && (
                                        <TableRow>
                                            <TableCell>
                                                Hivatkozás azonosító
                                            </TableCell>
                                            <TableCell>
                                                <ReferenceId
                                                    reference_id={
                                                        data.reference_id
                                                    }
                                                    reference_type={
                                                        data.reference_type ??
                                                        null
                                                    }
                                                />
                                            </TableCell>
                                        </TableRow>
                                    )}
                                    {data.reserved_until && (
                                        <TableRow>
                                            <TableCell>
                                                Lefoglalva eddig
                                            </TableCell>
                                            <TableCell>
                                                {formatDateLocal(
                                                    data.reserved_until,
                                                    claims?.loc,
                                                    claims?.tz,
                                                )}
                                            </TableCell>
                                        </TableRow>
                                    )}
                                    <TableRow>
                                        <TableCell>Státusz</TableCell>
                                        <TableCell>
                                            <Status status={data.status} />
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
                                        <TableCell>Módosítva</TableCell>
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
                    <ActivityFeed
                        resourceId={data.id}
                        resourceType="inventory_reservations"
                    />
                </>
            ) : null}
        </>
    );
}
