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
import {
    deleteItem,
    get_full,
    print,
} from "@/components/modules/services/lib/slice.ts";
import { type ServiceFull } from "@/components/modules/services/lib/interface.ts";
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
    formatNumber,
    openPopup,
    updateWindowWithPdfData,
} from "@/lib/utils.ts";
import { useNavigate } from "react-router";
import ActivityFeed from "@/components/modules/activity_feed/ActivityFeed";
import Status from "./Status";
import { Badge } from "@/components/ui/badge";
import { Link as LinkIcon, Pencil, Printer, Trash } from "lucide-react";
import { useAuth } from "@/hooks/use_auth";
import { getUserDisplayName } from "@/components/modules/users/lib/utils";
import { handleApiResult } from "@/lib/api/handleApiResult";
import { ButtonGroup } from "@/components/ui/button-group";
import { ActionTooltip } from "@/components/ui/action-tooltip";
import { DeleteConfirmation } from "@/components/ui/delete-confirmation";

export default function View() {
    const [data, setData] = React.useState<ServiceFull | null>(null);
    const dispatch = useAppDispatch();
    const params = useParams();
    const navigate = useNavigate();
    const { claims } = useAuth();

    useEffect(() => {
        if (typeof params["id"] === "string") {
            dispatch(get_full({ uuid: params["id"] }))
                .unwrap()
                .then((result) => {
                    handleApiResult(result, {
                        onSuccess: ({ data }) => {
                            if (typeof data !== "undefined") {
                                setData(data);
                            }
                        },
                    });
                })
                .catch(() => undefined);
        }
    }, [dispatch, params]);

    const handleDelete = (id: string) => {
        dispatch(deleteItem({ uuid: id }))
            .unwrap()
            .then((result) => {
                handleApiResult(result, {
                    onSuccess: () => {
                        navigate(-1);
                    },
                });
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

    return (
        <>
            {data !== null ? (
                <>
                    <Card className={"mx-auto"}>
                        <CardHeader>
                            <CardTitle>Szolgáltatás</CardTitle>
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
                                            to={`/szolgaltatas/modositas/${data.id}`}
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
                                        <TableCell>Megnevezés</TableCell>
                                        <TableCell>{data.name}</TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Leírás</TableCell>
                                        <TableCell>
                                            {data.description ?? ""}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Alapértelmezett ár
                                        </TableCell>
                                        <TableCell>
                                            {data.default_price
                                                ? formatNumber(
                                                      data.default_price,
                                                  )
                                                : "N/A"}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Alapértelmezett adózás
                                        </TableCell>
                                        <TableCell>
                                            {data.default_tax ? (
                                                <NavLink
                                                    to={`/ado/reszletek/${data.default_tax.id}`}
                                                >
                                                    {
                                                        data.default_tax
                                                            .description
                                                    }{" "}
                                                    <LinkIcon
                                                        size={15}
                                                        className="inline"
                                                    />
                                                </NavLink>
                                            ) : (
                                                "N/A"
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>
                                            Alapértelmezett pénznem
                                        </TableCell>
                                        <TableCell>
                                            {data.currency ? (
                                                <Badge variant="secondary">
                                                    {data.currency.code}
                                                </Badge>
                                            ) : (
                                                "N/A"
                                            )}
                                        </TableCell>
                                    </TableRow>
                                    <TableRow>
                                        <TableCell>Mértékegység</TableCell>
                                        <TableCell>
                                            <Badge variant="secondary">
                                                {
                                                    data.unit_of_measure
                                                        .unit_of_measure
                                                }
                                            </Badge>
                                        </TableCell>
                                    </TableRow>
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
                    <ActivityFeed
                        resourceId={data.id}
                        resourceType="services"
                    />
                </>
            ) : null}
        </>
    );
}
