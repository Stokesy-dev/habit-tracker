begin;
create table public.little_schedules(
 user_id uuid default auth.uid() references auth.users on delete cascade,
 day integer not null, habits jsonb not null, goal integer not null, base integer not null,
 primary key(user_id,day), check(goal between 1 and base and jsonb_array_length(habits)>0));
create table public.little_checks(
 user_id uuid default auth.uid() references auth.users on delete cascade,
 habit text not null, day integer not null, done boolean not null,
 primary key(user_id,habit,day),
 check(day <= (now() at time zone 'Asia/Kolkata')::date-date '1970-01-01'));
alter table public.little_schedules enable row level security;
alter table public.little_checks enable row level security;
create policy own_schedule on public.little_schedules for all to authenticated using(user_id=auth.uid()) with check(user_id=auth.uid());
create policy own_checks on public.little_checks for all to authenticated using(user_id=auth.uid()) with check(user_id=auth.uid());
revoke all on public.little_schedules,public.little_checks from anon,public;
grant select,insert,update on public.little_schedules,public.little_checks to authenticated;
alter publication supabase_realtime add table public.little_schedules,public.little_checks;
create function public.little_read() returns jsonb language sql stable security invoker set search_path=public as $$
 select jsonb_build_object('plans',coalesce((select jsonb_object_agg(day::text,to_jsonb(s)-'user_id'-'day') from little_schedules s where s.user_id=auth.uid()),'{}'),
 'checks',coalesce((select jsonb_agg(jsonb_build_array(day,habit)) from little_checks where user_id=auth.uid() and done),'[]'));
$$;
create function public.little_write(owner_id uuid, op jsonb) returns void language plpgsql security invoker set search_path=public as $$
declare d integer:=(op->>'day')::integer; p jsonb:=op->'plan';
begin
 if auth.uid() is null or owner_id is distinct from auth.uid() then raise exception 'Sign in again'; end if;
 perform pg_advisory_xact_lock(hashtext(owner_id::text));
 if p is not null then
 if d > (now() at time zone 'Asia/Kolkata')::date-date '1970-01-01' then raise exception 'Future schedule';end if;
 if op->>'kind'='init' and exists(select from little_schedules where user_id=auth.uid()) then return;end if;
 insert into little_schedules(day,habits,goal,base) values(d,p->'habits',(p->>'goal')::int,(p->>'base')::int)
 on conflict(user_id,day) do update set habits=excluded.habits,goal=excluded.goal,base=excluded.base;
 else
 if not exists(select from little_schedules where user_id=auth.uid() and day<=d) then raise exception 'Before tracking';end if;
 insert into little_checks(day,habit,done) values(d,op->>'habit',(op->>'done')::boolean)
 on conflict(user_id,habit,day) do update set done=excluded.done;
 end if;
end $$;
revoke execute on function public.little_read(),public.little_write(uuid,jsonb) from public,anon;
grant execute on function public.little_read(),public.little_write(uuid,jsonb) to authenticated;
commit;
