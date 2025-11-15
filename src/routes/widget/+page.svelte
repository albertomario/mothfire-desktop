<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  async function closeWindow() {
    await invoke("close_widget");
  }
</script>

<main>
  <button class="close-btn" onclick={closeWindow}>Close</button>
  <div class="content">
    <h2>Tray Widget</h2>
    <p>This is a system tray widget.</p>
  </div>
</main>

<style>
  :global(body) {
    margin: 0;
    padding: 0;
    overflow: hidden;
  }

  main {
    margin: 0;
    padding: 10px;
    background: #333;
    color: #fff;
    font-family: Arial, sans-serif;
    width: 300px;
    height: 200px;
    border-radius: 8px;
    box-shadow: 0 4px 8px rgba(0, 0, 0, 0.5);
    position: relative;
    user-select: none;
    box-sizing: border-box;
  }

  .close-btn {
    position: absolute;
    top: 10px;
    right: 10px;
    background: #ff4444;
    border: none;
    border-radius: 4px;
    color: white;
    padding: 5px 10px;
    cursor: pointer;
    font-size: 14px;
  }

  .close-btn:hover {
    background: #cc0000;
  }

  .content {
    padding: 20px;
    text-align: center;
    margin-top: 20px;
  }

  .content h2 {
    margin: 0 0 10px 0;
    font-size: 20px;
  }

  .content p {
    margin: 0;
    font-size: 14px;
    color: #ccc;
  }
</style>
