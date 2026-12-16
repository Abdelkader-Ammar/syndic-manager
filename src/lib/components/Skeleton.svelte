<script lang="ts">
  // Placeholder block shown while data loads. Invisible for the first 150 ms so instant loads never flash.
  let { class: cls = '' }: { class?: string } = $props()
</script>

<span class="skeleton block rounded-[6px] bg-raised {cls}" aria-hidden="true"></span>

<style>
  .skeleton {
    animation:
      appear 0ms 150ms both,
      pulse 1.4s 150ms ease-in-out infinite;
  }
  @keyframes appear {
    from {
      opacity: 0;
    }
  }
  @keyframes pulse {
    50% {
      opacity: 0.5;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .skeleton {
      animation: appear 0ms 150ms both;
    }
  }
</style>
