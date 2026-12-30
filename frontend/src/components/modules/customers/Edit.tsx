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

import React, { useCallback, useEffect, useMemo } from "react";
import type { z } from "zod";
import { Button, Checkbox, FieldErrorV2, Input } from "@/components/ui";
import { useAppDispatch } from "@/store/hooks.ts";
import {
    create,
    get_full,
    update,
} from "@/components/modules/customers/lib/slice.ts";
import {
    Select,
    SelectContent,
    SelectItem,
    SelectTrigger,
    SelectValue,
} from "@/components/ui/select.tsx";
import { useNavigate } from "react-router";
import { useParams } from "react-router";
import { ConditionalCard } from "@/components/ui/card.tsx";
import type {
    Customer,
    CustomerErrors,
} from "@/components/modules/customers/lib/interface.ts";
import {
    Field,
    FieldGroup,
    FieldLabel,
    FieldLegend,
    FieldSet,
} from "@/components/ui/field";
import Address from "@/components/modules/address/Address";
import type { AddressErrors } from "@/components/modules/address/lib/interface";
import type { customerFormSchema } from "./lib/schemas";
import {
    normalizeAddress,
    defaultAddress,
} from "@/components/modules/address/lib/utils";
import { handleApiResult } from "@/lib/api/handleApiResult";
import { toast } from "@/components/ui/toast-lib";

interface EditProps {
    showCard?: boolean;
    createOnly?: boolean;
    onSuccess?: (customer: Customer) => void;
    onCancel?: () => void;
}

type CustomerFormState = z.infer<typeof customerFormSchema>;

export default function Edit({
    showCard = true,
    createOnly = false,
    onSuccess = undefined,
    onCancel = undefined,
}: EditProps) {
    const params = useParams();
    const id = createOnly ? null : (params["id"] ?? null);
    const [form, setForm] = React.useState<CustomerFormState>({
        customer_type: "natural",
        name: "",
        contact_name: "",
        email: "",
        phone_number: "",
        status: "active",
        billing_address: undefined,
        mailing_address: undefined,
    });
    const savedBillingAddress =
        React.useRef<CustomerFormState["billing_address"]>(undefined);
    const dispatch = useAppDispatch();
    const navigate = useNavigate();
    const [errors, setErrors] = React.useState<CustomerErrors | null>(null);

    function setFormField<Key extends keyof CustomerFormState>(
        field: Key,
        value: CustomerFormState[Key],
    ) {
        setForm((prev) => ({ ...prev, [field]: value }));
    }

    const handleNeedMailingAddressChange = () => {
        if (
            form.mailing_address === null ||
            typeof form.mailing_address === "undefined"
        ) {
            setFormField("mailing_address", defaultAddress());
        } else {
            setFormField("mailing_address", undefined);
        }
    };

    const handleNeedBillingAddressChange = () => {
        if (form.billing_address == null) {
            setFormField(
                "billing_address",
                savedBillingAddress.current ?? defaultAddress(),
            );
        } else {
            savedBillingAddress.current = form.billing_address;
            setFormField("billing_address", undefined);
            setErrors((prev) => {
                if (!prev) return prev;
                const billingAddressErrors = { ...prev.billing_address };
                for (const field of Object.keys(billingAddressErrors)) {
                    billingAddressErrors[field] = null;
                }
                return { ...prev, billing_address: billingAddressErrors };
            });
        }
    };

    const handleCreate = async () => {
        const result = await dispatch(
            create({
                input: {
                    ...form,
                    id,
                },
            }),
        ).unwrap();

        handleApiResult(result, {
            onSuccess: ({ data }) => {
                toast.add({
                    type: "success",
                    title: "A mentés sikeresen megtörtént!",
                });
                if (typeof onSuccess === "function") {
                    onSuccess(data);
                } else {
                    navigate(`/vevo/reszletek/${data.id}`);
                }
            },
            onFieldErrors: setErrors,
        });
    };

    const handleCancel = useCallback(
        (e: React.MouseEvent) => {
            e.preventDefault();
            if (typeof onCancel === "function") {
                onCancel();
            } else {
                navigate(-1);
            }
        },
        [navigate, onCancel],
    );

    const handleUpdate = async () => {
        const result = await dispatch(
            update({
                input: {
                    ...form,
                    id,
                },
            }),
        ).unwrap();

        handleApiResult(result, {
            onSuccess: ({ data }) => {
                toast.add({
                    type: "success",
                    title: "A mentés sikeresen megtörtént!",
                });
                navigate(`/vevo/reszletek/${data.id}`);
            },
            onFieldErrors: setErrors,
        });
    };

    useEffect(() => {
        if (typeof id === "string") {
            dispatch(get_full({ uuid: id }))
                .unwrap()
                .then(async (result) => {
                    handleApiResult(result, {
                        onSuccess: ({ data }) => {
                            if (typeof data !== "undefined") {
                                const {
                                    customer_type,
                                    name,
                                    contact_name,
                                    email,
                                    phone_number,
                                    status,
                                    billing_address,
                                    mailing_address,
                                } = data;

                                savedBillingAddress.current = undefined;
                                setForm({
                                    customer_type,
                                    name,
                                    contact_name: contact_name ?? "",
                                    email: email ?? "",
                                    phone_number: phone_number ?? "",
                                    status,
                                    billing_address:
                                        normalizeAddress(billing_address),
                                    mailing_address:
                                        normalizeAddress(mailing_address),
                                });
                            }
                        },
                    });
                });
        }
    }, [dispatch, id, setErrors]);

    const handleSubmit = async (e: React.SubmitEvent) => {
        e.preventDefault();
        if (typeof id === "string") {
            handleUpdate();
        } else {
            handleCreate();
        }
    };

    type AddressKey = "billing_address" | "mailing_address";

    const addressErrorSetter = useCallback(
        (key: AddressKey) =>
            <T extends keyof AddressErrors>(value: string | null, field: T) =>
                setErrors((prev) => {
                    if (!prev) return prev;
                    // already in the desired state → keep the same reference
                    if ((prev[key]?.[field] ?? null) === value) return prev;
                    return { ...prev, [key]: { ...prev[key], [field]: value } };
                }),
        [],
    );

    const setBillingAddressErrors = useMemo(
        () => addressErrorSetter("billing_address"),
        [addressErrorSetter],
    );
    const setMailingAddressErrors = useMemo(
        () => addressErrorSetter("mailing_address"),
        [addressErrorSetter],
    );

    type FlatErrorKey = Exclude<
        keyof CustomerErrors,
        "billing_address" | "mailing_address"
    >;

    const clearError = (field: FlatErrorKey) => {
        setErrors((prev) =>
            prev && prev[field] != null ? { ...prev, [field]: null } : prev,
        );
    };

    const isInvalidField = (field: keyof CustomerErrors) =>
        typeof errors?.[field] === "string";

    return (
        <>
            <ConditionalCard showCard={showCard} className={"max-w-lg mx-auto"}>
                <form
                    onSubmit={handleSubmit}
                    className="space-y-4"
                    autoComplete={"off"}
                >
                    <FieldSet>
                        <FieldLegend>
                            {`Vevő ${id ? "módosítás" : "létrehozás"}`}
                        </FieldLegend>
                        <FieldGroup>
                            <Field
                                data-invalid={isInvalidField("customer_type")}
                            >
                                <FieldLabel htmlFor="customer_type">
                                    Típus
                                </FieldLabel>
                                <Select
                                    value={form.customer_type}
                                    onValueChange={(val) => {
                                        clearError("customer_type");
                                        setFormField("customer_type", val);
                                    }}
                                >
                                    <SelectTrigger
                                        className={"w-full"}
                                        aria-invalid={isInvalidField(
                                            "customer_type",
                                        )}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="natural">
                                            Természetes személy
                                        </SelectItem>
                                        <SelectItem value="legal">
                                            Jogi személy
                                        </SelectItem>
                                    </SelectContent>
                                </Select>
                                <FieldErrorV2 error={errors?.customer_type} />
                            </Field>
                            <Field data-invalid={isInvalidField("name")}>
                                <FieldLabel htmlFor="name">
                                    {form.customer_type === "legal"
                                        ? "Jogi személy neve"
                                        : "Név"}
                                </FieldLabel>
                                <Input
                                    id="name"
                                    type="text"
                                    placeholder={
                                        form.customer_type === "legal"
                                            ? "Példa Kft."
                                            : "Példa Béla"
                                    }
                                    value={form.name}
                                    onChange={(e) => {
                                        clearError("name");
                                        setFormField("name", e.target.value);
                                    }}
                                    aria-invalid={isInvalidField("name")}
                                />
                                <FieldErrorV2 error={errors?.name} />
                            </Field>
                            {form.customer_type === "legal" ? (
                                <>
                                    <Field
                                        data-invalid={isInvalidField(
                                            "contact_name",
                                        )}
                                    >
                                        <FieldLabel htmlFor="contact_name">
                                            Kapcsolattartó neve
                                        </FieldLabel>
                                        <Input
                                            id="contact_name"
                                            type="text"
                                            placeholder="Példa Béla"
                                            value={form.contact_name}
                                            onChange={(e) => {
                                                clearError("contact_name");
                                                setFormField(
                                                    "contact_name",
                                                    e.target.value,
                                                );
                                            }}
                                            aria-invalid={isInvalidField(
                                                "contact_name",
                                            )}
                                        />

                                        <FieldErrorV2
                                            error={errors?.contact_name}
                                        />
                                    </Field>
                                </>
                            ) : null}
                            <Field data-invalid={isInvalidField("email")}>
                                <FieldLabel htmlFor="email">
                                    {form.customer_type === "legal"
                                        ? "Kapcsolattartó e-mail címe"
                                        : "E-mail cím"}
                                </FieldLabel>
                                <Input
                                    id="email"
                                    type="text"
                                    placeholder="pelda@kovacsdavid.dev"
                                    value={form.email}
                                    onChange={(e) => {
                                        clearError("email");
                                        setFormField("email", e.target.value);
                                    }}
                                    aria-invalid={isInvalidField("email")}
                                />
                                <FieldErrorV2 error={errors?.email} />
                            </Field>
                            <Field
                                data-invalid={isInvalidField("phone_number")}
                            >
                                <FieldLabel htmlFor="phone_number">
                                    {form.customer_type === "legal"
                                        ? "Kapcsolattartó telefonszáma"
                                        : "Telefonszám"}
                                </FieldLabel>
                                <Input
                                    id="phone_number"
                                    type="text"
                                    placeholder="+36301234567"
                                    value={form.phone_number}
                                    onChange={(e) => {
                                        clearError("phone_number");
                                        setFormField(
                                            "phone_number",
                                            e.target.value,
                                        );
                                    }}
                                    aria-invalid={isInvalidField(
                                        "phone_number",
                                    )}
                                />
                                <FieldErrorV2 error={errors?.phone_number} />
                            </Field>
                            <Field data-invalid={isInvalidField("status")}>
                                <FieldLabel htmlFor="status">
                                    Státusz
                                </FieldLabel>
                                <Select
                                    value={form.status}
                                    onValueChange={(val) => {
                                        clearError("status");
                                        setFormField("status", val);
                                    }}
                                >
                                    <SelectTrigger
                                        className={"w-full"}
                                        aria-invalid={isInvalidField("status")}
                                    >
                                        <SelectValue />
                                    </SelectTrigger>
                                    <SelectContent>
                                        <SelectItem value="active">
                                            Aktív
                                        </SelectItem>
                                        <SelectItem value="lead">
                                            Érdeklődő
                                        </SelectItem>
                                        <SelectItem value="prospect">
                                            Lehetséges vevő
                                        </SelectItem>
                                        <SelectItem value="inactive">
                                            Inaktív
                                        </SelectItem>
                                    </SelectContent>
                                </Select>
                                <FieldErrorV2 error={errors?.status} />
                            </Field>
                        </FieldGroup>
                    </FieldSet>
                    <FieldGroup className="mt-8">
                        <Field orientation="horizontal">
                            <Checkbox
                                id="need_billing_address"
                                checked={form.billing_address != null}
                                onCheckedChange={handleNeedBillingAddressChange}
                            />
                            <FieldLabel htmlFor="need_billing_address">
                                Számlázási cím megadása
                            </FieldLabel>
                        </Field>
                    </FieldGroup>

                    <div className="mt-8">
                        <Address
                            label="Számlázási cím"
                            value={form.billing_address}
                            onChange={(value) =>
                                setFormField("billing_address", value)
                            }
                            errors={errors?.billing_address}
                            setErrors={setBillingAddressErrors}
                        />
                    </div>

                    <FieldGroup className="mt-8">
                        <Field orientation="horizontal">
                            <Checkbox
                                id="need_mailing_address"
                                checked={
                                    !(
                                        form.mailing_address === null ||
                                        typeof form.mailing_address ===
                                            "undefined"
                                    )
                                }
                                onCheckedChange={() =>
                                    handleNeedMailingAddressChange()
                                }
                            />
                            <FieldLabel htmlFor="need_mailing_address">
                                Levelezési cím megadása
                            </FieldLabel>
                        </Field>
                    </FieldGroup>

                    <Address
                        label="Levelezési cím"
                        value={form.mailing_address}
                        onChange={(value) =>
                            setFormField("mailing_address", value)
                        }
                        errors={errors?.mailing_address}
                        setErrors={setMailingAddressErrors}
                    />
                    <Field orientation="horizontal">
                        <div className="text-right mt-8 w-full">
                            <Button
                                className="mr-3"
                                variant="outline"
                                onClick={handleCancel}
                            >
                                Mégse
                            </Button>
                            <Button type="submit">
                                {id ? "Módosítás" : "Létrehozás"}
                            </Button>
                        </div>
                    </Field>
                </form>
            </ConditionalCard>
        </>
    );
}
