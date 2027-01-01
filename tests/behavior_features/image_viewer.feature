Feature: Images can be inspected without leaving the file manager
  Background:
    Given an isolated acceptance workspace

  Scenario: F3 displays image details and zoom controls
    Given a PNG image named "photo.png" with size 2 by 1
    When I dispatch the keys "F3"
    And the image preview finishes loading
    Then the overlay is the viewer
    And the rendered screen contains "photo.png"
    And the rendered screen contains "PNG"
    And the rendered screen contains "2×1"
    And the rendered screen contains "0 Fit"
    And the image is rendered in its original color
    When I dispatch the keys "+"
    Then the rendered screen contains "2x"
    When I dispatch the keys "0"
    Then the rendered screen contains "1x"
    When I dispatch the keys "Esc"
    Then the overlay is closed
    And the left panel cursor selects "photo.png"

  Scenario: F3 closes an open image viewer
    Given a PNG image named "photo.png" with size 2 by 1
    When I dispatch the keys "F3 F3"
    Then the overlay is closed
    And the left panel cursor selects "photo.png"

  Scenario: A corrupt image shows an error and returns to the file panel
    Given a corrupt PNG image named "broken.png"
    When I dispatch the keys "F3"
    And the image preview finishes loading
    Then the rendered screen contains "Cannot show image:"
    And the rendered screen contains "Enter to open externally"
    When I dispatch the keys "Esc"
    Then the overlay is closed
    And the left panel cursor selects "broken.png"

  Scenario: Quick view follows the selection and restores the other panel
    Given a PNG image named "first.png" with size 2 by 1
    And a PNG image named "second.png" with size 3 by 2
    When I dispatch the keys "Ctrl+Q"
    And the image preview finishes loading
    Then the right quick view shows "second.png" as a 3 by 2 image
    And the image is rendered in its original color
    When I dispatch the keys "Up"
    And the image preview finishes loading
    Then the right quick view shows "first.png" as a 2 by 1 image
    And the image is rendered in its original color
    When I dispatch the keys "Ctrl+Q"
    Then the right panel is a file list
    And the left panel cursor selects "first.png"

  Scenario: Quick view loads an image whose filename is wider than the panel
    Given a PNG image named "photo-with-a-name-longer-than-the-right-panel-can-display-in-one-line.png" with size 4 by 3
    When I dispatch the keys "Ctrl+Q"
    And the image preview finishes loading
    Then the right quick view shows "photo-with-a-name-longer-than-the-right-panel-can-display-in-one-line.png" as a 4 by 3 image
    And the image is rendered in its original color

  Scenario: Arrow keys walk the pictures of the folder
    Given a PNG image named "a.png" with size 2 by 1
    And a PNG image named "b.png" with size 3 by 2
    When I dispatch the keys "F3 Left"
    And the image preview finishes loading
    Then the rendered screen contains "2×1"
    When I dispatch the keys "Right"
    And the image preview finishes loading
    Then the rendered screen contains "3×2"
    When I dispatch the keys "Esc"
    Then the left panel cursor selects "b.png"

  Scenario: Enter opens a gallery of the folder and Enter again a picture from it
    Given a PNG image named "a.png" with size 2 by 1
    And a PNG image named "b.png" with size 30 by 20
    When I dispatch the keys "F3 Enter"
    And the gallery finishes loading
    Then the rendered screen contains "Gallery│2/2"
    And the rendered screen contains "Enter Open"
    And the image is rendered in its original color
    When I dispatch the keys "Left Enter"
    And the image preview finishes loading
    Then the rendered screen contains "2×1"
    When I dispatch the keys "Esc"
    Then the overlay is closed
    And the left panel cursor selects "a.png"

  Scenario: F3 displays an animated GIF showing its dimensions and first frame color
    Given an animated GIF named "anim.gif" with size 2 by 1
    When I dispatch the keys "F3"
    And the image preview finishes loading
    Then the overlay is the viewer
    And the rendered screen contains "anim.gif"
    And the rendered screen contains "GIF"
    And the rendered screen contains "2×1"
    And the image is rendered in its original color
    And the rendered screen does not contain RGB color 200, 100, 50

  Scenario: F3 displays a WebP image with its dimensions and original color
    Given a WEBP format image named "photo.webp" with size 3 by 2
    When I dispatch the keys "F3"
    And the image preview finishes loading
    Then the overlay is the viewer
    And the rendered screen contains "photo.webp"
    And the rendered screen contains "WEBP"
    And the rendered screen contains "3×2"
    And the image is rendered in its original color

  Scenario: F3 displays a BMP image with its dimensions and original color
    Given a BMP format image named "bitmap.bmp" with size 2 by 2
    When I dispatch the keys "F3"
    And the image preview finishes loading
    Then the overlay is the viewer
    And the rendered screen contains "bitmap.bmp"
    And the rendered screen contains "BMP"
    And the rendered screen contains "2×2"
    And the image is rendered in its original color

  Scenario: Quick view decodes WebP and BMP images as selection moves
    Given a BMP format image named "bitmap.bmp" with size 2 by 2
    And a WEBP format image named "photo.webp" with size 3 by 2
    When I dispatch the keys "Ctrl+Q"
    And the image preview finishes loading
    Then the right quick view shows "photo.webp" as a 3 by 2 WEBP image
    And the image is rendered in its original color
    When I dispatch the keys "Up"
    And the image preview finishes loading
    Then the right quick view shows "bitmap.bmp" as a 2 by 2 BMP image
    And the image is rendered in its original color
