//! The schema the Rails app left behind (`database/rails_structure.sql`), for the tables this app
//! keeps. Every statement is `IF NOT EXISTS`, so on the production database, which Rails built,
//! this migration changes nothing and Laravel only records it; on a fresh database, such as a
//! test copy, it builds the same tables, sequences and indexes. Never replace it with a
//! `schema:dump`: Laravel replays a dump onto any database that has no recorded migrations.
use laravel::db::AnyTransaction;

const STATEMENTS: &[&str] = &[
    "CREATE EXTENSION IF NOT EXISTS pg_trgm WITH SCHEMA public",
    "CREATE TABLE IF NOT EXISTS public.challenges (
        id bigserial PRIMARY KEY,
        nonce_digest character varying NOT NULL,
        expires_at timestamp(6) without time zone NOT NULL,
        consumed_at timestamp(6) without time zone,
        created_at timestamp(6) without time zone NOT NULL,
        updated_at timestamp(6) without time zone NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS public.reports (
        id bigserial PRIMARY KEY,
        public_id uuid NOT NULL,
        omarchy_version character varying NOT NULL,
        omarchy_channel character varying DEFAULT 'stable'::character varying NOT NULL,
        vendor character varying NOT NULL,
        product character varying NOT NULL,
        family character varying,
        chassis character varying,
        cpu_model character varying NOT NULL,
        cpu_vendor character varying,
        cpu_arch character varying NOT NULL,
        cpu_cores integer DEFAULT 0 NOT NULL,
        memory_bytes bigint DEFAULT 0 NOT NULL,
        gpus jsonb DEFAULT '[]'::jsonb NOT NULL,
        uefi boolean DEFAULT false NOT NULL,
        tpm_present boolean DEFAULT false NOT NULL,
        secure_boot_enabled boolean DEFAULT false NOT NULL,
        facts jsonb DEFAULT '{}'::jsonb NOT NULL,
        model_key character varying NOT NULL,
        model_slug character varying NOT NULL,
        search_document character varying DEFAULT ''::character varying NOT NULL,
        created_at timestamp(6) without time zone NOT NULL,
        updated_at timestamp(6) without time zone NOT NULL,
        instance_digest character varying NOT NULL,
        hidden_at timestamp(6) without time zone,
        card_key character varying NOT NULL
    )",
    "CREATE TABLE IF NOT EXISTS public.users (
        id bigserial PRIMARY KEY,
        email_address character varying NOT NULL,
        password_digest character varying NOT NULL,
        admin boolean DEFAULT false NOT NULL,
        created_at timestamp(6) without time zone NOT NULL,
        updated_at timestamp(6) without time zone NOT NULL
    )",
    "CREATE UNIQUE INDEX IF NOT EXISTS index_challenges_on_nonce_digest ON public.challenges USING btree (nonce_digest)",
    "CREATE INDEX IF NOT EXISTS index_reports_on_card_key ON public.reports USING btree (card_key)",
    "CREATE UNIQUE INDEX IF NOT EXISTS index_reports_on_instance_digest ON public.reports USING btree (instance_digest)",
    "CREATE INDEX IF NOT EXISTS index_reports_on_model_key ON public.reports USING btree (model_key)",
    "CREATE INDEX IF NOT EXISTS index_reports_on_model_slug ON public.reports USING btree (model_slug)",
    "CREATE UNIQUE INDEX IF NOT EXISTS index_reports_on_public_id ON public.reports USING btree (public_id)",
    "CREATE INDEX IF NOT EXISTS index_reports_on_search_document ON public.reports USING gin (search_document public.gin_trgm_ops)",
    "CREATE UNIQUE INDEX IF NOT EXISTS index_users_on_email_address ON public.users USING btree (email_address)",
];

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    for statement in STATEMENTS {
        tx.query(*statement).statement().await?;
    }

    Ok(())
}
