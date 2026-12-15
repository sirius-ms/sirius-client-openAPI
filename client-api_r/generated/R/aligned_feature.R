#' Create a new AlignedFeature
#'
#' @description
#' The AlignedFeature contains the ID of a feature (aligned over runs) together with some read-only information  that might be displayed in some summary view.
#'
#' @docType class
#' @title AlignedFeature
#' @description AlignedFeature Class
#' @format An \code{R6Class} generator object
#' @field alignedFeatureId Unique identifier of the aligned feature within the project. character [optional]
#' @field compoundId Identifier of the compound the feature belongs to.  Features that are different adducts or isotopologues of the same molecule share it. character [optional]
#' @field name Informative, human-readable name of the feature. character [optional]
#' @field externalFeatureId Externally provided FeatureId (e.g. by some preprocessing tool).  This FeatureId is NOT used by SIRIUS but is stored to ease mapping information back to the source. character [optional]
#' @field ionMass Mass-to-charge ratio (m/z) of the precursor ion of the feature. numeric [optional]
#' @field intensity  \link{Intensity} [optional]
#' @field charge Ion mode (charge) the feature has been measured in. integer
#' @field detectedAdducts Adducts that have been detected for the feature during preprocessing.  Never empty: if no adduct could be detected, the unknown ion type matching the feature's  charge ([M+?]+ or [M+?]-) is reported instead, so every feature is filterable by adduct. list(character)
#' @field rtStartSeconds Start of the retention time range the feature was detected in, in seconds. numeric [optional]
#' @field rtEndSeconds End of the retention time range the feature was detected in, in seconds. numeric [optional]
#' @field rtApexSeconds Retention time of the intensity apex of the feature, in seconds. numeric [optional]
#' @field quality Overall quality of the feature. NOT_APPLICABLE if no quality data is available character [optional]
#' @field hasMs1 If true, the feature has at least one MS1 spectrum character [optional]
#' @field hasMsMs If true, the feature has at least one MS/MS spectrum character [optional]
#' @field msData  \link{MsData} [optional]
#' @field topAnnotations  \link{FeatureAnnotations} [optional]
#' @field topAnnotationsDeNovo  \link{FeatureAnnotations} [optional]
#' @field computing Write lock for the feature. If the feature is locked no write operations are possible.  True if any computation is modifying the feature or its results. character [optional]
#' @field computedTools  \link{ComputedSubtools} [optional]
#' @field qualities Qualities per top level quality category. named list(character) [optional]
#' @field tags Key: tagName, value: tag named list(\link{Tag}) [optional]
#' @importFrom R6 R6Class
#' @importFrom jsonlite fromJSON toJSON
#' @export
AlignedFeature <- R6::R6Class(
  "AlignedFeature",
  public = list(
    `alignedFeatureId` = NULL,
    `compoundId` = NULL,
    `name` = NULL,
    `externalFeatureId` = NULL,
    `ionMass` = NULL,
    `intensity` = NULL,
    `charge` = NULL,
    `detectedAdducts` = NULL,
    `rtStartSeconds` = NULL,
    `rtEndSeconds` = NULL,
    `rtApexSeconds` = NULL,
    `quality` = NULL,
    `hasMs1` = NULL,
    `hasMsMs` = NULL,
    `msData` = NULL,
    `topAnnotations` = NULL,
    `topAnnotationsDeNovo` = NULL,
    `computing` = NULL,
    `computedTools` = NULL,
    `qualities` = NULL,
    `tags` = NULL,

    #' @description
    #' Initialize a new AlignedFeature class.
    #'
    #' @param charge Ion mode (charge) the feature has been measured in.
    #' @param detectedAdducts Adducts that have been detected for the feature during preprocessing.  Never empty: if no adduct could be detected, the unknown ion type matching the feature's  charge ([M+?]+ or [M+?]-) is reported instead, so every feature is filterable by adduct.
    #' @param alignedFeatureId Unique identifier of the aligned feature within the project.
    #' @param compoundId Identifier of the compound the feature belongs to.  Features that are different adducts or isotopologues of the same molecule share it.
    #' @param name Informative, human-readable name of the feature.
    #' @param externalFeatureId Externally provided FeatureId (e.g. by some preprocessing tool).  This FeatureId is NOT used by SIRIUS but is stored to ease mapping information back to the source.
    #' @param ionMass Mass-to-charge ratio (m/z) of the precursor ion of the feature.
    #' @param intensity intensity
    #' @param rtStartSeconds Start of the retention time range the feature was detected in, in seconds.
    #' @param rtEndSeconds End of the retention time range the feature was detected in, in seconds.
    #' @param rtApexSeconds Retention time of the intensity apex of the feature, in seconds.
    #' @param quality Overall quality of the feature. NOT_APPLICABLE if no quality data is available
    #' @param hasMs1 If true, the feature has at least one MS1 spectrum
    #' @param hasMsMs If true, the feature has at least one MS/MS spectrum
    #' @param msData msData
    #' @param topAnnotations topAnnotations
    #' @param topAnnotationsDeNovo topAnnotationsDeNovo
    #' @param computing Write lock for the feature. If the feature is locked no write operations are possible.  True if any computation is modifying the feature or its results.
    #' @param computedTools computedTools
    #' @param qualities Qualities per top level quality category.
    #' @param tags Key: tagName, value: tag
    #' @param ... Other optional arguments.
    initialize = function(`charge`, `detectedAdducts`, `alignedFeatureId` = NULL, `compoundId` = NULL, `name` = NULL, `externalFeatureId` = NULL, `ionMass` = NULL, `intensity` = NULL, `rtStartSeconds` = NULL, `rtEndSeconds` = NULL, `rtApexSeconds` = NULL, `quality` = NULL, `hasMs1` = NULL, `hasMsMs` = NULL, `msData` = NULL, `topAnnotations` = NULL, `topAnnotationsDeNovo` = NULL, `computing` = NULL, `computedTools` = NULL, `qualities` = NULL, `tags` = NULL, ...) {
      if (!missing(`charge`)) {
        if (!(is.numeric(`charge`) && length(`charge`) == 1)) {
          stop(paste("Error! Invalid data for `charge`. Must be an integer:", `charge`))
        }
        self$`charge` <- `charge`
      }
      if (!missing(`detectedAdducts`)) {
        stopifnot(is.vector(`detectedAdducts`), length(`detectedAdducts`) != 0)
        sapply(`detectedAdducts`, function(x) stopifnot(is.character(x)))
        if (!identical(`detectedAdducts`, unique(`detectedAdducts`))) {
          stop("Error! Items in `detectedAdducts` are not unique.")
        }
        self$`detectedAdducts` <- `detectedAdducts`
      }
      if (!is.null(`alignedFeatureId`)) {
        if (!(is.character(`alignedFeatureId`) && length(`alignedFeatureId`) == 1)) {
          stop(paste("Error! Invalid data for `alignedFeatureId`. Must be a string:", `alignedFeatureId`))
        }
        self$`alignedFeatureId` <- `alignedFeatureId`
      }
      if (!is.null(`compoundId`)) {
        if (!(is.character(`compoundId`) && length(`compoundId`) == 1)) {
          stop(paste("Error! Invalid data for `compoundId`. Must be a string:", `compoundId`))
        }
        self$`compoundId` <- `compoundId`
      }
      if (!is.null(`name`)) {
        if (!(is.character(`name`) && length(`name`) == 1)) {
          stop(paste("Error! Invalid data for `name`. Must be a string:", `name`))
        }
        self$`name` <- `name`
      }
      if (!is.null(`externalFeatureId`)) {
        if (!(is.character(`externalFeatureId`) && length(`externalFeatureId`) == 1)) {
          stop(paste("Error! Invalid data for `externalFeatureId`. Must be a string:", `externalFeatureId`))
        }
        self$`externalFeatureId` <- `externalFeatureId`
      }
      if (!is.null(`ionMass`)) {
        if (!(is.numeric(`ionMass`) && length(`ionMass`) == 1)) {
          stop(paste("Error! Invalid data for `ionMass`. Must be a number:", `ionMass`))
        }
        self$`ionMass` <- `ionMass`
      }
      if (!is.null(`intensity`)) {
        stopifnot(R6::is.R6(`intensity`))
        self$`intensity` <- `intensity`
      }
      if (!is.null(`rtStartSeconds`)) {
        if (!(is.numeric(`rtStartSeconds`) && length(`rtStartSeconds`) == 1)) {
          stop(paste("Error! Invalid data for `rtStartSeconds`. Must be a number:", `rtStartSeconds`))
        }
        self$`rtStartSeconds` <- `rtStartSeconds`
      }
      if (!is.null(`rtEndSeconds`)) {
        if (!(is.numeric(`rtEndSeconds`) && length(`rtEndSeconds`) == 1)) {
          stop(paste("Error! Invalid data for `rtEndSeconds`. Must be a number:", `rtEndSeconds`))
        }
        self$`rtEndSeconds` <- `rtEndSeconds`
      }
      if (!is.null(`rtApexSeconds`)) {
        if (!(is.numeric(`rtApexSeconds`) && length(`rtApexSeconds`) == 1)) {
          stop(paste("Error! Invalid data for `rtApexSeconds`. Must be a number:", `rtApexSeconds`))
        }
        self$`rtApexSeconds` <- `rtApexSeconds`
      }
      if (!is.null(`quality`)) {
        if (!(`quality` %in% c("NOT_APPLICABLE", "LOWEST", "BAD", "DECENT", "GOOD"))) {
          stop(paste("Error! \"", `quality`, "\" cannot be assigned to `quality`. Must be \"NOT_APPLICABLE\", \"LOWEST\", \"BAD\", \"DECENT\", \"GOOD\".", sep = ""))
        }
        if (!(is.character(`quality`) && length(`quality`) == 1)) {
          stop(paste("Error! Invalid data for `quality`. Must be a string:", `quality`))
        }
        self$`quality` <- `quality`
      }
      if (!is.null(`hasMs1`)) {
        if (!(is.logical(`hasMs1`) && length(`hasMs1`) == 1)) {
          stop(paste("Error! Invalid data for `hasMs1`. Must be a boolean:", `hasMs1`))
        }
        self$`hasMs1` <- `hasMs1`
      }
      if (!is.null(`hasMsMs`)) {
        if (!(is.logical(`hasMsMs`) && length(`hasMsMs`) == 1)) {
          stop(paste("Error! Invalid data for `hasMsMs`. Must be a boolean:", `hasMsMs`))
        }
        self$`hasMsMs` <- `hasMsMs`
      }
      if (!is.null(`msData`)) {
        stopifnot(R6::is.R6(`msData`))
        self$`msData` <- `msData`
      }
      if (!is.null(`topAnnotations`)) {
        stopifnot(R6::is.R6(`topAnnotations`))
        self$`topAnnotations` <- `topAnnotations`
      }
      if (!is.null(`topAnnotationsDeNovo`)) {
        stopifnot(R6::is.R6(`topAnnotationsDeNovo`))
        self$`topAnnotationsDeNovo` <- `topAnnotationsDeNovo`
      }
      if (!is.null(`computing`)) {
        if (!(is.logical(`computing`) && length(`computing`) == 1)) {
          stop(paste("Error! Invalid data for `computing`. Must be a boolean:", `computing`))
        }
        self$`computing` <- `computing`
      }
      if (!is.null(`computedTools`)) {
        stopifnot(R6::is.R6(`computedTools`))
        self$`computedTools` <- `computedTools`
      }
      if (!is.null(`qualities`)) {
        stopifnot(is.vector(`qualities`), length(`qualities`) != 0)
        sapply(`qualities`, function(x) stopifnot(is.character(x)))
        self$`qualities` <- `qualities`
      }
      if (!is.null(`tags`)) {
        stopifnot(is.vector(`tags`), length(`tags`) != 0)
        sapply(`tags`, function(x) stopifnot(R6::is.R6(x)))
        self$`tags` <- `tags`
      }
    },

    #' @description
    #' Convert to an R object. This method is deprecated. Use `toSimpleType()` instead.
    toJSON = function() {
      .Deprecated(new = "toSimpleType", msg = "Use the '$toSimpleType()' method instead since that is more clearly named. Use '$toJSONString()' to get a JSON string")
      return(self$toSimpleType())
    },

    #' @description
    #' Convert to a List
    #'
    #' Convert the R6 object to a list to work more easily with other tooling.
    #'
    #' @return AlignedFeature as a base R list.
    #' @examples
    #' # convert array of AlignedFeature (x) to a data frame
    #' \dontrun{
    #' library(purrr)
    #' library(tibble)
    #' df <- x |> map(\(y)y$toList()) |> map(as_tibble) |> list_rbind()
    #' df
    #' }
    toList = function() {
      return(self$toSimpleType())
    },

    #' @description
    #' Convert AlignedFeature to a base R type
    #'
    #' @return A base R type, e.g. a list or numeric/character array.
    toSimpleType = function() {
      AlignedFeatureObject <- list()
      if (!is.null(self$`alignedFeatureId`)) {
        AlignedFeatureObject[["alignedFeatureId"]] <-
          self$`alignedFeatureId`
      }
      if (!is.null(self$`compoundId`)) {
        AlignedFeatureObject[["compoundId"]] <-
          self$`compoundId`
      }
      if (!is.null(self$`name`)) {
        AlignedFeatureObject[["name"]] <-
          self$`name`
      }
      if (!is.null(self$`externalFeatureId`)) {
        AlignedFeatureObject[["externalFeatureId"]] <-
          self$`externalFeatureId`
      }
      if (!is.null(self$`ionMass`)) {
        AlignedFeatureObject[["ionMass"]] <-
          self$`ionMass`
      }
      if (!is.null(self$`intensity`)) {
        AlignedFeatureObject[["intensity"]] <-
          self$`intensity`$toSimpleType()
      }
      if (!is.null(self$`charge`)) {
        AlignedFeatureObject[["charge"]] <-
          self$`charge`
      }
      if (!is.null(self$`detectedAdducts`)) {
        AlignedFeatureObject[["detectedAdducts"]] <-
          self$`detectedAdducts`
      }
      if (!is.null(self$`rtStartSeconds`)) {
        AlignedFeatureObject[["rtStartSeconds"]] <-
          self$`rtStartSeconds`
      }
      if (!is.null(self$`rtEndSeconds`)) {
        AlignedFeatureObject[["rtEndSeconds"]] <-
          self$`rtEndSeconds`
      }
      if (!is.null(self$`rtApexSeconds`)) {
        AlignedFeatureObject[["rtApexSeconds"]] <-
          self$`rtApexSeconds`
      }
      if (!is.null(self$`quality`)) {
        AlignedFeatureObject[["quality"]] <-
          self$`quality`
      }
      if (!is.null(self$`hasMs1`)) {
        AlignedFeatureObject[["hasMs1"]] <-
          self$`hasMs1`
      }
      if (!is.null(self$`hasMsMs`)) {
        AlignedFeatureObject[["hasMsMs"]] <-
          self$`hasMsMs`
      }
      if (!is.null(self$`msData`)) {
        AlignedFeatureObject[["msData"]] <-
          self$`msData`$toSimpleType()
      }
      if (!is.null(self$`topAnnotations`)) {
        AlignedFeatureObject[["topAnnotations"]] <-
          self$`topAnnotations`$toSimpleType()
      }
      if (!is.null(self$`topAnnotationsDeNovo`)) {
        AlignedFeatureObject[["topAnnotationsDeNovo"]] <-
          self$`topAnnotationsDeNovo`$toSimpleType()
      }
      if (!is.null(self$`computing`)) {
        AlignedFeatureObject[["computing"]] <-
          self$`computing`
      }
      if (!is.null(self$`computedTools`)) {
        AlignedFeatureObject[["computedTools"]] <-
          self$`computedTools`$toSimpleType()
      }
      if (!is.null(self$`qualities`)) {
        AlignedFeatureObject[["qualities"]] <-
          self$`qualities`
      }
      if (!is.null(self$`tags`)) {
        AlignedFeatureObject[["tags"]] <-
          lapply(self$`tags`, function(x) x$toSimpleType())
      }
      return(AlignedFeatureObject)
    },

    #' @description
    #' Deserialize JSON string into an instance of AlignedFeature
    #'
    #' @param input_json the JSON input
    #' @return the instance of AlignedFeature
    fromJSON = function(input_json) {
      this_object <- jsonlite::fromJSON(input_json)
      if (!is.null(this_object$`alignedFeatureId`)) {
        self$`alignedFeatureId` <- this_object$`alignedFeatureId`
      }
      if (!is.null(this_object$`compoundId`)) {
        self$`compoundId` <- this_object$`compoundId`
      }
      if (!is.null(this_object$`name`)) {
        self$`name` <- this_object$`name`
      }
      if (!is.null(this_object$`externalFeatureId`)) {
        self$`externalFeatureId` <- this_object$`externalFeatureId`
      }
      if (!is.null(this_object$`ionMass`)) {
        self$`ionMass` <- this_object$`ionMass`
      }
      if (!is.null(this_object$`intensity`)) {
        `intensity_object` <- Intensity$new()
        `intensity_object`$fromJSON(jsonlite::toJSON(this_object$`intensity`, auto_unbox = TRUE, digits = NA, null = 'null'))
        self$`intensity` <- `intensity_object`
      }
      if (!is.null(this_object$`charge`)) {
        self$`charge` <- this_object$`charge`
      }
      if (!is.null(this_object$`detectedAdducts`)) {
        self$`detectedAdducts` <- ApiClient$new()$deserializeObj(this_object$`detectedAdducts`, "set[character]", loadNamespace("RSirius"))
        if (!identical(self$`detectedAdducts`, unique(self$`detectedAdducts`))) {
          stop("Error! Items in `detectedAdducts` are not unique.")
        }
      }
      if (!is.null(this_object$`rtStartSeconds`)) {
        self$`rtStartSeconds` <- this_object$`rtStartSeconds`
      }
      if (!is.null(this_object$`rtEndSeconds`)) {
        self$`rtEndSeconds` <- this_object$`rtEndSeconds`
      }
      if (!is.null(this_object$`rtApexSeconds`)) {
        self$`rtApexSeconds` <- this_object$`rtApexSeconds`
      }
      if (!is.null(this_object$`quality`)) {
        if (!is.null(this_object$`quality`) && !(this_object$`quality` %in% c("NOT_APPLICABLE", "LOWEST", "BAD", "DECENT", "GOOD"))) {
          stop(paste("Error! \"", this_object$`quality`, "\" cannot be assigned to `quality`. Must be \"NOT_APPLICABLE\", \"LOWEST\", \"BAD\", \"DECENT\", \"GOOD\".", sep = ""))
        }
        self$`quality` <- this_object$`quality`
      }
      if (!is.null(this_object$`hasMs1`)) {
        self$`hasMs1` <- this_object$`hasMs1`
      }
      if (!is.null(this_object$`hasMsMs`)) {
        self$`hasMsMs` <- this_object$`hasMsMs`
      }
      if (!is.null(this_object$`msData`)) {
        `msdata_object` <- MsData$new()
        `msdata_object`$fromJSON(jsonlite::toJSON(this_object$`msData`, auto_unbox = TRUE, digits = NA, null = 'null'))
        self$`msData` <- `msdata_object`
      }
      if (!is.null(this_object$`topAnnotations`)) {
        `topannotations_object` <- FeatureAnnotations$new()
        `topannotations_object`$fromJSON(jsonlite::toJSON(this_object$`topAnnotations`, auto_unbox = TRUE, digits = NA, null = 'null'))
        self$`topAnnotations` <- `topannotations_object`
      }
      if (!is.null(this_object$`topAnnotationsDeNovo`)) {
        `topannotationsdenovo_object` <- FeatureAnnotations$new()
        `topannotationsdenovo_object`$fromJSON(jsonlite::toJSON(this_object$`topAnnotationsDeNovo`, auto_unbox = TRUE, digits = NA, null = 'null'))
        self$`topAnnotationsDeNovo` <- `topannotationsdenovo_object`
      }
      if (!is.null(this_object$`computing`)) {
        self$`computing` <- this_object$`computing`
      }
      if (!is.null(this_object$`computedTools`)) {
        `computedtools_object` <- ComputedSubtools$new()
        `computedtools_object`$fromJSON(jsonlite::toJSON(this_object$`computedTools`, auto_unbox = TRUE, digits = NA, null = 'null'))
        self$`computedTools` <- `computedtools_object`
      }
      if (!is.null(this_object$`qualities`)) {
        self$`qualities` <- ApiClient$new()$deserializeObj(this_object$`qualities`, "map(character)", loadNamespace("RSirius"))
      }
      if (!is.null(this_object$`tags`)) {
        self$`tags` <- ApiClient$new()$deserializeObj(this_object$`tags`, "map(Tag)", loadNamespace("RSirius"))
      }
      self
    },

    #' @description
    #' To JSON String
    #' 
    #' @param ... Parameters passed to `jsonlite::toJSON`
    #' @return AlignedFeature in JSON format
    toJSONString = function(...) {
      simple <- self$toSimpleType()
      json <- jsonlite::toJSON(simple, auto_unbox = TRUE, digits = NA, null = 'null', ...)
      return(as.character(jsonlite::minify(json)))
    },

    #' @description
    #' Deserialize JSON string into an instance of AlignedFeature
    #'
    #' @param input_json the JSON input
    #' @return the instance of AlignedFeature
    fromJSONString = function(input_json) {
      this_object <- jsonlite::fromJSON(input_json)
      self$`alignedFeatureId` <- this_object$`alignedFeatureId`
      self$`compoundId` <- this_object$`compoundId`
      self$`name` <- this_object$`name`
      self$`externalFeatureId` <- this_object$`externalFeatureId`
      self$`ionMass` <- this_object$`ionMass`
      self$`intensity` <- Intensity$new()$fromJSON(jsonlite::toJSON(this_object$`intensity`, auto_unbox = TRUE, digits = NA, null = 'null'))
      self$`charge` <- this_object$`charge`
      self$`detectedAdducts` <- ApiClient$new()$deserializeObj(this_object$`detectedAdducts`, "set[character]", loadNamespace("RSirius"))
      if (!identical(self$`detectedAdducts`, unique(self$`detectedAdducts`))) {
        stop("Error! Items in `detectedAdducts` are not unique.")
      }
      self$`rtStartSeconds` <- this_object$`rtStartSeconds`
      self$`rtEndSeconds` <- this_object$`rtEndSeconds`
      self$`rtApexSeconds` <- this_object$`rtApexSeconds`
      if (!is.null(this_object$`quality`) && !(this_object$`quality` %in% c("NOT_APPLICABLE", "LOWEST", "BAD", "DECENT", "GOOD"))) {
        stop(paste("Error! \"", this_object$`quality`, "\" cannot be assigned to `quality`. Must be \"NOT_APPLICABLE\", \"LOWEST\", \"BAD\", \"DECENT\", \"GOOD\".", sep = ""))
      }
      self$`quality` <- this_object$`quality`
      self$`hasMs1` <- this_object$`hasMs1`
      self$`hasMsMs` <- this_object$`hasMsMs`
      self$`msData` <- MsData$new()$fromJSON(jsonlite::toJSON(this_object$`msData`, auto_unbox = TRUE, digits = NA, null = 'null'))
      self$`topAnnotations` <- FeatureAnnotations$new()$fromJSON(jsonlite::toJSON(this_object$`topAnnotations`, auto_unbox = TRUE, digits = NA, null = 'null'))
      self$`topAnnotationsDeNovo` <- FeatureAnnotations$new()$fromJSON(jsonlite::toJSON(this_object$`topAnnotationsDeNovo`, auto_unbox = TRUE, digits = NA, null = 'null'))
      self$`computing` <- this_object$`computing`
      self$`computedTools` <- ComputedSubtools$new()$fromJSON(jsonlite::toJSON(this_object$`computedTools`, auto_unbox = TRUE, digits = NA, null = 'null'))
      self$`qualities` <- ApiClient$new()$deserializeObj(this_object$`qualities`, "map(character)", loadNamespace("RSirius"))
      self$`tags` <- ApiClient$new()$deserializeObj(this_object$`tags`, "map(Tag)", loadNamespace("RSirius"))
      self
    },

    #' @description
    #' Validate JSON input with respect to AlignedFeature and throw an exception if invalid
    #'
    #' @param input the JSON input
    validateJSON = function(input) {
      input_json <- jsonlite::fromJSON(input)
      # check the required field `charge`
      if (!is.null(input_json$`charge`)) {
        if (!(is.numeric(input_json$`charge`) && length(input_json$`charge`) == 1)) {
          stop(paste("Error! Invalid data for `charge`. Must be an integer:", input_json$`charge`))
        }
      } else {
        stop(paste("The JSON input `", input, "` is invalid for AlignedFeature: the required field `charge` is missing."))
      }
      # check the required field `detectedAdducts`
      if (!is.null(input_json$`detectedAdducts`)) {
        stopifnot(is.vector(input_json$`detectedAdducts`), length(input_json$`detectedAdducts`) != 0)
        if (!identical(input_json$`detectedAdducts`, unique(input_json$`detectedAdducts`))) {
          stop("Error! Items in `detectedAdducts` are not unique.")
        }
        tmp <- sapply(input_json$`detectedAdducts`, function(x) stopifnot(is.character(x)))
      } else {
        stop(paste("The JSON input `", input, "` is invalid for AlignedFeature: the required field `detectedAdducts` is missing."))
      }
    },

    #' @description
    #' To string (JSON format)
    #'
    #' @return String representation of AlignedFeature
    toString = function() {
      self$toJSONString()
    },

    #' @description
    #' Return true if the values in all fields are valid.
    #'
    #' @return true if the values in all fields are valid.
    isValid = function() {
      # check if the required `charge` is null
      if (is.null(self$`charge`)) {
        return(FALSE)
      }

      # check if the required `detectedAdducts` is null
      if (is.null(self$`detectedAdducts`)) {
        return(FALSE)
      }


      TRUE
    },

    #' @description
    #' Return a list of invalid fields (if any).
    #'
    #' @return A list of invalid fields (if any).
    getInvalidFields = function() {
      invalid_fields <- list()
      # check if the required `charge` is null
      if (is.null(self$`charge`)) {
        invalid_fields["charge"] <- "Non-nullable required field `charge` cannot be null."
      }

      # check if the required `detectedAdducts` is null
      if (is.null(self$`detectedAdducts`)) {
        invalid_fields["detectedAdducts"] <- "Non-nullable required field `detectedAdducts` cannot be null."
      }


      invalid_fields
    },

    #' @description
    #' Print the object
    print = function() {
      print(jsonlite::prettify(self$toJSONString()))
      invisible(self)
    }
  ),
  # Lock the class to prevent modifications to the method or field
  lock_class = TRUE
)
## Uncomment below to unlock the class to allow modifications of the method or field
# AlignedFeature$unlock()
#
## Below is an example to define the print function
# AlignedFeature$set("public", "print", function(...) {
#   print(jsonlite::prettify(self$toJSONString()))
#   invisible(self)
# })
## Uncomment below to lock the class to prevent modifications to the method or field
# AlignedFeature$lock()

