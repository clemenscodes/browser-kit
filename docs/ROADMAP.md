# Roadmap

This document states the finished product and nothing else: no history, no progress and no dates.

## Goal

Browser Kit gives a web application in Rust the platform of the browser behind ports, whatever framework
renders its pages, so the logic of the application is tested without a browser.

## Requirements

- Texts are saved, read and deleted under a key, compressed where a program composes it so.
- A text is downloaded as a file with a name and a media type.
- The file picker of an input element opens by the identifier of the element.
- The focus moves through the elements of a container in both directions, and to the first element a list
  of selectors finds.
- A frame with a header, a body and a footer is a contract without a framework.
- Every error of the browser reaches the caller.
- Every adapter is tested in a real browser.
- Every license in the graph of the dependencies is in the list of `deny.toml`.
- The product ships for `wasm32-unknown-unknown`. Its domain, its application and the adapters without a
  browser also build for `x86_64-unknown-linux-gnu`.

## Approach

The one family is `browser`. Its core contains the entry, the file, the focus ring and the exception, its
application the use cases, and its infrastructure one adapter for every port and tool. It has no
presentation, because its consumers are the programs.
