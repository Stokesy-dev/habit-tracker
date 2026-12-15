begin;
insert into auth.users(id) values('00000000-0000-4000-a000-000000000001'),('00000000-0000-4000-a000-000000000002');
do $$begin if has_function_privilege('anon','public.little_read()','execute') then raise exception 'anonymous access'; end if;end$$;
set local role authenticated;
set local request.jwt.claim.sub='00000000-0000-4000-a000-000000000001';
do $$begin
perform little_write(auth.uid(),'{"day":1,"plan":{"goal":1,"base":1,"habits":[{"id":"a"}]}}');
for i in 1..2 loop perform little_write(auth.uid(),'{"day":1,"habit":"a","done":true}');end loop;
if jsonb_array_length(little_read()->'checks')<>1 then raise exception 'duplicate';end if;
end$$;
set local request.jwt.claim.sub='00000000-0000-4000-a000-000000000002';
do $$begin
if little_read()<>'{"plans":{},"checks":[]}'::jsonb then raise exception 'read leak';end if;
begin insert into little_checks values('00000000-0000-4000-a000-000000000001','b',1,true);raise exception 'write leak';exception when insufficient_privilege then null;end;
end$$;
rollback;
