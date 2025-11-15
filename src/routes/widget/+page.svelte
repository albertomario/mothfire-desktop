<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import { onMount } from "svelte";
  import "../../lib/styles/design-system.css";

  let activeTab = "components";
  let showModal = false;
  let isDarkTheme = false;

  async function closeWindow() {
    await invoke("close_widget");
  }

  onMount(() => {
    // Detect system theme preference
    if (window.matchMedia && window.matchMedia('(prefers-color-scheme: dark)').matches) {
      isDarkTheme = true;
      document.documentElement.setAttribute('data-theme', 'dark');
    }

    // Listen for theme changes
    window.matchMedia('(prefers-color-scheme: dark)').addEventListener('change', e => {
      isDarkTheme = e.matches;
      document.documentElement.setAttribute('data-theme', e.matches ? 'dark' : 'light');
    });
  });

  function toggleTheme() {
    isDarkTheme = !isDarkTheme;
    document.documentElement.setAttribute('data-theme', isDarkTheme ? 'dark' : 'light');
  }
</script>

<main>
  <div class="widget-header">
    <h3>Mothfire Widget</h3>
    <div class="header-actions">
      <button class="btn btn-icon btn-ghost" onclick={toggleTheme} title="Toggle theme">
        {#if isDarkTheme}
          ☀️
        {:else}
          🌙
        {/if}
      </button>
      <button class="btn btn-icon btn-danger" onclick={closeWindow} title="Close">
        ✕
      </button>
    </div>
  </div>

  <div class="tabs">
    <button class="tab" class:active={activeTab === "components"} onclick={() => activeTab = "components"}>
      Components
    </button>
    <button class="tab" class:active={activeTab === "lists"} onclick={() => activeTab = "lists"}>
      Lists
    </button>
    <button class="tab" class:active={activeTab === "forms"} onclick={() => activeTab = "forms"}>
      Forms
    </button>
  </div>

  <div class="widget-content">
    {#if activeTab === "components"}
      <div class="section">
        <h4 class="mb-sm">Buttons</h4>
        <div class="flex gap-sm mb-md" style="flex-wrap: wrap;">
          <button class="btn btn-primary">Primary</button>
          <button class="btn btn-secondary">Secondary</button>
          <button class="btn btn-success">Success</button>
          <button class="btn btn-danger">Danger</button>
          <button class="btn btn-ghost">Ghost</button>
        </div>

        <h4 class="mb-sm">Button Sizes</h4>
        <div class="flex gap-sm mb-md items-center">
          <button class="btn btn-primary btn-sm">Small</button>
          <button class="btn btn-primary">Default</button>
          <button class="btn btn-primary btn-lg">Large</button>
        </div>

        <h4 class="mb-sm">Badges</h4>
        <div class="flex gap-sm mb-md" style="flex-wrap: wrap;">
          <span class="badge badge-primary">Primary</span>
          <span class="badge badge-secondary">Secondary</span>
          <span class="badge badge-success">Success</span>
          <span class="badge badge-warning">Warning</span>
          <span class="badge badge-danger">Danger</span>
          <span class="badge badge-info">Info</span>
        </div>

        <h4 class="mb-sm">Modal</h4>
        <button class="btn btn-secondary" onclick={() => showModal = true}>
          Open Modal
        </button>
      </div>
    {/if}

    {#if activeTab === "lists"}
      <div class="section">
        <h4 class="mb-sm">Task List</h4>
        <ul class="list">
          <li class="list-item list-item-clickable">
            <div class="list-item-content">
              <div class="list-item-title">Complete project documentation</div>
              <div class="list-item-subtitle">Due today at 5:00 PM</div>
            </div>
            <div class="list-item-action">
              <span class="badge badge-warning">Pending</span>
            </div>
          </li>
          <li class="list-item list-item-clickable">
            <div class="list-item-content">
              <div class="list-item-title">Review pull requests</div>
              <div class="list-item-subtitle">3 items remaining</div>
            </div>
            <div class="list-item-action">
              <span class="badge badge-info">In Progress</span>
            </div>
          </li>
          <li class="list-item list-item-clickable">
            <div class="list-item-content">
              <div class="list-item-title">Deploy to production</div>
              <div class="list-item-subtitle">Completed 2 hours ago</div>
            </div>
            <div class="list-item-action">
              <span class="badge badge-success">Done</span>
            </div>
          </li>
          <li class="list-item list-item-clickable">
            <div class="list-item-content">
              <div class="list-item-title">Update dependencies</div>
              <div class="list-item-subtitle">12 packages need updating</div>
            </div>
            <div class="list-item-action">
              <span class="badge badge-danger">High Priority</span>
            </div>
          </li>
        </ul>
      </div>
    {/if}

    {#if activeTab === "forms"}
      <div class="section">
        <h4 class="mb-sm">Input Fields</h4>
        <div class="mb-md">
          <label class="text-sm text-secondary mb-xs" style="display: block;">Email</label>
          <input type="email" class="input" placeholder="Enter your email" />
        </div>
        <div class="mb-md">
          <label class="text-sm text-secondary mb-xs" style="display: block;">Message</label>
          <input type="text" class="input" placeholder="Type a message..." />
        </div>
        <div class="flex gap-sm">
          <button class="btn btn-primary">Submit</button>
          <button class="btn btn-secondary">Cancel</button>
        </div>
      </div>
    {/if}
  </div>
</main>

{#if showModal}
  <div class="modal-backdrop" onclick={() => showModal = false}>
    <div class="modal" onclick={(e) => e.stopPropagation()}>
      <div class="modal-header">
        <h3 class="modal-title">Confirm Action</h3>
        <button class="btn btn-icon btn-ghost" onclick={() => showModal = false}>✕</button>
      </div>
      <div class="modal-body">
        <p class="text-secondary">Are you sure you want to proceed with this action? This cannot be undone.</p>
      </div>
      <div class="modal-footer">
        <button class="btn btn-secondary" onclick={() => showModal = false}>Cancel</button>
        <button class="btn btn-danger" onclick={() => showModal = false}>Confirm</button>
      </div>
    </div>
  </div>
{/if}

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    overflow: hidden;
  }

  main {
    width: 360px;
    height: 480px;
    display: flex;
    flex-direction: column;
    background-color: var(--bg-primary);
    border-radius: var(--radius-lg);
    box-shadow: var(--shadow-xl);
    overflow: hidden;
  }

  .widget-header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: var(--spacing-md);
    border-bottom: 1px solid var(--border-primary);
    background-color: var(--bg-secondary);
  }

  .widget-header h3 {
    margin: 0;
    font-size: var(--font-size-lg);
    font-weight: var(--font-weight-semibold);
    color: var(--text-primary);
  }

  .header-actions {
    display: flex;
    gap: var(--spacing-xs);
  }

  .widget-content {
    flex: 1;
    overflow-y: auto;
    padding: var(--spacing-md);
  }

  .section {
    margin-bottom: var(--spacing-md);
  }

  .section:last-child {
    margin-bottom: 0;
  }

  h4 {
    font-size: var(--font-size-base);
    font-weight: var(--font-weight-semibold);
    color: var(--text-primary);
    margin: 0;
  }
</style>
