<script lang="ts">
  import FailureText from '../components/FailureText.svelte';
  import { onMount, tick } from 'svelte';
  import Button from '../components/Button.svelte';
  import AuthLayout from '../components/AuthLayout.svelte';
  import Disclosure from '../components/Disclosure.svelte';
  import Field from '../components/Field.svelte';
  import PasswordField from '../components/shell/PasswordField.svelte';
  import { ApiError, api } from '../lib/api';
  import { navigate, query } from '../lib/router.svelte';
  import { checkSession } from '../lib/session.svelte';

  let remember = $state(false);
  let busy = $state(false);
  let error = $state('');
  let rejected = $state(false);
  // Only the host knows whether this is a local browser. Recovery runs outside it.
  let program = $state('');

  onMount(async () => {
    try {
      program = (await api.auth.status()).creds_program ?? '';
    } catch {
      // The sign-in form works without the reset help.
    }
  });

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    if (busy) return;
    // Read the fields themselves: a browser can fill saved values in
    // without the input events a binding relies on.
    const form = new FormData(event.currentTarget as HTMLFormElement);
    busy = true;
    error = '';
    try {
      await api.auth.login(String(form.get('username') ?? '').trim(), String(form.get('password') ?? ''), remember);
      const next = query('next');
      navigate(next && next.startsWith('/') && !next.startsWith('//') ? next : '/', { replace: true });
      await checkSession();
    } catch (failure) {
      rejected = failure instanceof ApiError && failure.status === 401;
      error = failure instanceof Error ? failure.message : String(failure);
      void tick().then(() => {
        const password = document.getElementById('password') as HTMLInputElement | null;
        password?.focus();
        password?.select();
      });
    } finally {
      busy = false;
    }
  }
</script>

<AuthLayout art>
  <header>
    <h1>Sign in</h1>
    <p>Use your MintOS Server account or open MintRemote through Pipeline Control.</p>
  </header>
  <form onsubmit={submit}>
    <Field label="Username" id="username">
      <input id="username" name="username" class="input" autocomplete="username" autocapitalize="none" spellcheck="false" required readonly={busy} />
    </Field>
    <PasswordField id="password" name="password" label="Password" {busy} />
    <label class="remember" inert={busy}><input type="checkbox" bind:checked={remember} /> Keep me signed in on this browser</label>
    {#if error}<div class="notice danger" role="alert"><FailureText title={rejected ? 'Check the username and password.' : 'This PC could not sign you in.'} detail={error} /></div>{/if}
    <Button type="submit" variant="primary" {busy}>Sign in</Button>
    <div class="pipeline-hint">
      <span>Authenticated in Pipeline Control?</span>
      <a href="https://panel.egorfomin.ru/?tab=screen" target="_blank" rel="noreferrer">Open Screen in the panel ↗</a>
    </div>
    <div class="forgot">
      <Disclosure variant="inline" title="Forgot password?">
        {#if program}
          {#if program.toLowerCase().endsWith('.exe')}
            <p>On this PC, open the Windows Start menu and choose <strong>Reset MintRemote password</strong>. Approve the administrator prompt, then set a new password.</p>
            <p>Using the portable version? Hold Shift while opening <strong>Start MintRemote.exe</strong>.</p>
          {:else}
            <p>On Linux, run <code>mintremote --help</code> as the user who runs MintRemote to see the local sign-in options.</p>
          {/if}
          <p>A profile imported from another host keeps the sign-in it had there.</p>
        {:else}
          <p>Open this page on the PC itself. It shows there how to set a new one.</p>
        {/if}
      </Disclosure>
    </div>
  </form>
</AuthLayout>

<style>
  .pipeline-hint {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--accent-line);
    border-radius: var(--radius);
    background: var(--accent-soft);
    font-size: var(--text-xs);
    color: var(--ink-2);
  }
  .pipeline-hint a {
    display: inline-flex;
    align-items: center;
    min-height: 44px;
    text-wrap: balance;
    color: var(--accent-text);
    font-weight: var(--weight-semibold);
    text-decoration: none;
  }
  .pipeline-hint a:hover {
    text-decoration: underline;
  }
  .forgot {
    font-size: var(--text-sm);
    color: var(--ink-2);
  }
  /* Keep the summary's keyboard focus ring clear of the instructions. */
  .forgot :global(.inline > summary) {
    margin-block-end: 0;
  }
  .forgot p + p {
    margin-top: var(--space-2);
  }
  .forgot code {
    color: var(--ink);
    overflow-wrap: anywhere;
    user-select: all;
  }
</style>
