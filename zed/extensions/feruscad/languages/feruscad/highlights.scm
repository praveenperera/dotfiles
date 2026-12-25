; Comments

(doc_comment) @comment.doc
(line_comment) @comment
(block_comment) @comment

; Keywords

[
  "let"
  "fn"
  "struct"
  "enum"
  "input"
  "match"
  "if"
  "else"
  "for"
  "in"
  "with"
  "return"
] @keyword

; Literals

(boolean_literal) @boolean
(integer_literal) @number
(float_literal) @number
(unit_suffix) @type

(string_literal
  "\"" @string)
(string_content) @string
(escape_sequence) @string.escape

; Operators

[
  "+"
  "-"
  "*"
  "/"
  "%"
  "^"
  "=="
  "!="
  "<"
  "<="
  ">"
  ">="
  "&&"
  "||"
  "!"
  "?"
  "="
  ".."
  "..="
  "->"
  "=>"
  "|"
] @operator

(rest_pattern) @operator

; Punctuation

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
] @punctuation.bracket

[
  ","
  ":"
  ";"
  "."
  "::"
] @punctuation.delimiter

; Catch-all variables and types (Zed uses last-match-wins)

(identifier) @variable
(type_identifier) @type

; Specific punctuation overrides (after generic brackets and operators)

(string_interpolation
  "{" @punctuation.special
  "}" @punctuation.special)

(generic_type
  "<" @punctuation.bracket
  ">" @punctuation.bracket)

; Built-in variable and all 187 built-in/SDK types

((identifier) @variable.special
  (#eq? @variable.special "printer"))

((type_identifier) @type.builtin
  (#any-of? @type.builtin
    "Across"
    "Angle"
    "Area"
    "Assembly"
    "Axis"
    "Balance"
    "Bar"
    "BevelGears"
    "Body"
    "Bool"
    "Bore"
    "BoreEnd"
    "BoreStep"
    "Bounds2"
    "Bounds3"
    "Brim"
    "Color"
    "Corner"
    "CornerFinder"
    "CutGrip"
    "Density"
    "Design"
    "Direction"
    "Drawing"
    "DrawingAt"
    "DrawingFile"
    "DrawnWidth"
    "DrillHead"
    "DroppedPiece"
    "Edge"
    "EdgeChoice"
    "EdgeFinder"
    "EdgeFinish"
    "EdgeRound"
    "EdgeShape"
    "Edges"
    "Face"
    "FaceChoice"
    "FaceFinder"
    "FaceName"
    "Faces"
    "Fault"
    "FaultCode"
    "Feature"
    "FeatureFinder"
    "FeatureKind"
    "FewerTriangles"
    "Filament"
    "File"
    "FileOutline"
    "FileUnit"
    "FilledHole"
    "Fit"
    "FitSide"
    "Follow"
    "Font"
    "Force"
    "FrameBodies"
    "FreePatch"
    "FreeSkin"
    "FreeSurface"
    "Gap"
    "Gear"
    "GearDrive"
    "GearHand"
    "GearMesh"
    "GivesWay"
    "Graded"
    "GripEnd"
    "GripPattern"
    "GripPrint"
    "Gripped"
    "Halves"
    "Hand"
    "HeightMap"
    "HoleEnd"
    "Implicit"
    "Inlaid"
    "InlayFit"
    "InnerFacing"
    "InnerSurface"
    "Int"
    "Joint"
    "LaidTexture"
    "Lapped"
    "LatticeSurface"
    "Legibility"
    "Length"
    "LineEnds"
    "List"
    "LoftCourse"
    "LoftEnd"
    "Loop"
    "MainBox"
    "Mass"
    "Mate"
    "Mated"
    "Member"
    "MemberPair"
    "MeshFaults"
    "MeshFile"
    "Move"
    "Nozzle"
    "Number"
    "OpenEnds"
    "Option"
    "Order"
    "OutlineShape"
    "Painted"
    "Part"
    "PartFit"
    "Path"
    "PictureChannel"
    "PipeArm"
    "Plane"
    "PlanetaryGears"
    "PlanetarySet"
    "Point2"
    "Point3"
    "Pressure"
    "PrintDirection"
    "PrintDirections"
    "PrintGoal"
    "PrintedFace"
    "Printer"
    "Projected"
    "RadiusAt"
    "Relief"
    "ReliefPrint"
    "RepairReport"
    "Repaired"
    "Requirement"
    "Result"
    "RoundLetters"
    "RoundRoom"
    "ScaleSource"
    "ScannedPart"
    "Seam"
    "Seat"
    "Section"
    "ShaftFlat"
    "SizeAt"
    "Skin"
    "Solid"
    "Spring"
    "SpringEnds"
    "SpringRise"
    "SpringShape"
    "SpringTip"
    "SpringWire"
    "StepBody"
    "StepDrive"
    "StepFile"
    "Summary"
    "Supports"
    "Surface"
    "SurfaceSpot"
    "SweepChange"
    "SweepFrame"
    "SweepSize"
    "SweepTwist"
    "SweepWall"
    "Temperature"
    "Text"
    "TextAlign"
    "TextRoom"
    "TexturePrint"
    "TextureSpan"
    "Textured"
    "ThinParts"
    "Time"
    "ToothLean"
    "ToothPlane"
    "ToothStress"
    "Torque"
    "TrainStress"
    "TwistAt"
    "Undercut"
    "Unrolled"
    "Verified"
    "Volume"
    "WallSide"
    "WallWay"
    "Walled"
    "WholeSkin"
    "Wire"
    "WormGears"))

; Enum variants

(enum_variant_name) @variant

(enum_variant
  name: (type_identifier) @variant)

(qualified_case_expression
  variant: (type_identifier) @variant)

(case_pattern
  variant: (type_identifier) @variant)

; Built-in constants and constructors

((type_identifier) @constant.builtin
  (#any-of? @constant.builtin
    "X"
    "Y"
    "Z"
    "GROUND"
    "FRONT"
    "SIDE"
    "STANDARD_NOZZLE"
    "None"))

((type_identifier) @constructor
  (#any-of? @constructor
    "Some"
    "Ok"
    "Err"))

; Functions and methods

(function_declaration
  name: (identifier) @function)

(call_expression
  function: (identifier) @function)

(call_expression
  function: (type_identifier) @constructor)

(method_call_expression
  method: (identifier) @function)

; Parameters, named arguments, and properties (after @keyword and @variable)

(parameter
  name: (identifier) @variable.parameter)

(named_argument
  name: _ @variable.parameter)

(field_declaration
  name: (identifier) @property)

(field_expression
  field: (identifier) @property)

(named_pattern_field
  name: (identifier) @property)
