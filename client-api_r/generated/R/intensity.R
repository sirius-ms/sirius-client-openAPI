#' Create a new Intensity
#'
#' @description
#' The MS1 intensity of a feature (aligned over runs), as peak height and as area under the chromatographic  peak, each in raw instrument counts and in percent of the strongest feature it is compared with.  <p>  The values in counts are the highest over the runs the feature was detected in, as in the quantification  table. Data imported without an LC-MS trace (peak lists, features imported through the API) has the height  of the precursor peak in its MS1 spectrum and no area.  <p>  The percentages compare the feature with the strongest feature its run has held - or, for a feature without  a run, with the strongest feature the project has held - and take the best run. The reference only ever  rises: after the strongest feature of a run is deleted, the remaining ones keep the percentage they had, so  none of them reaches 100.  <p>  Each value is null when it is unknown.
#'
#' @docType class
#' @title Intensity
#' @description Intensity Class
#' @format An \code{R6Class} generator object
#' @field apex Peak height: the highest apex intensity over the runs the feature was detected in, or the precursor peak  height for data without an LC-MS trace. In raw instrument counts. numeric [optional]
#' @field auc Area under the chromatographic peak: the highest over the runs the feature was detected in. In raw  instrument counts. Null for data without an LC-MS trace. numeric [optional]
#' @field apexPercent Peak height in percent of the highest peak height its run has held, the best over its runs:  <code>intensity.apexPercent:[10 TO *]</code> keeps the features that reach 10 \% of that in at least one run.  A feature without a run is compared with the highest peak height the project has held. numeric [optional]
#' @field aucPercent Area under the peak in percent of the highest area its run has held, the best over its runs.  Null for data without an LC-MS trace. numeric [optional]
#' @importFrom R6 R6Class
#' @importFrom jsonlite fromJSON toJSON
#' @export
Intensity <- R6::R6Class(
  "Intensity",
  public = list(
    `apex` = NULL,
    `auc` = NULL,
    `apexPercent` = NULL,
    `aucPercent` = NULL,

    #' @description
    #' Initialize a new Intensity class.
    #'
    #' @param apex Peak height: the highest apex intensity over the runs the feature was detected in, or the precursor peak  height for data without an LC-MS trace. In raw instrument counts.
    #' @param auc Area under the chromatographic peak: the highest over the runs the feature was detected in. In raw  instrument counts. Null for data without an LC-MS trace.
    #' @param apexPercent Peak height in percent of the highest peak height its run has held, the best over its runs:  <code>intensity.apexPercent:[10 TO *]</code> keeps the features that reach 10 \% of that in at least one run.  A feature without a run is compared with the highest peak height the project has held.
    #' @param aucPercent Area under the peak in percent of the highest area its run has held, the best over its runs.  Null for data without an LC-MS trace.
    #' @param ... Other optional arguments.
    initialize = function(`apex` = NULL, `auc` = NULL, `apexPercent` = NULL, `aucPercent` = NULL, ...) {
      if (!is.null(`apex`)) {
        if (!(is.numeric(`apex`) && length(`apex`) == 1)) {
          stop(paste("Error! Invalid data for `apex`. Must be a number:", `apex`))
        }
        self$`apex` <- `apex`
      }
      if (!is.null(`auc`)) {
        if (!(is.numeric(`auc`) && length(`auc`) == 1)) {
          stop(paste("Error! Invalid data for `auc`. Must be a number:", `auc`))
        }
        self$`auc` <- `auc`
      }
      if (!is.null(`apexPercent`)) {
        if (!(is.numeric(`apexPercent`) && length(`apexPercent`) == 1)) {
          stop(paste("Error! Invalid data for `apexPercent`. Must be a number:", `apexPercent`))
        }
        self$`apexPercent` <- `apexPercent`
      }
      if (!is.null(`aucPercent`)) {
        if (!(is.numeric(`aucPercent`) && length(`aucPercent`) == 1)) {
          stop(paste("Error! Invalid data for `aucPercent`. Must be a number:", `aucPercent`))
        }
        self$`aucPercent` <- `aucPercent`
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
    #' @return Intensity as a base R list.
    #' @examples
    #' # convert array of Intensity (x) to a data frame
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
    #' Convert Intensity to a base R type
    #'
    #' @return A base R type, e.g. a list or numeric/character array.
    toSimpleType = function() {
      IntensityObject <- list()
      if (!is.null(self$`apex`)) {
        IntensityObject[["apex"]] <-
          self$`apex`
      }
      if (!is.null(self$`auc`)) {
        IntensityObject[["auc"]] <-
          self$`auc`
      }
      if (!is.null(self$`apexPercent`)) {
        IntensityObject[["apexPercent"]] <-
          self$`apexPercent`
      }
      if (!is.null(self$`aucPercent`)) {
        IntensityObject[["aucPercent"]] <-
          self$`aucPercent`
      }
      return(IntensityObject)
    },

    #' @description
    #' Deserialize JSON string into an instance of Intensity
    #'
    #' @param input_json the JSON input
    #' @return the instance of Intensity
    fromJSON = function(input_json) {
      this_object <- jsonlite::fromJSON(input_json)
      if (!is.null(this_object$`apex`)) {
        self$`apex` <- this_object$`apex`
      }
      if (!is.null(this_object$`auc`)) {
        self$`auc` <- this_object$`auc`
      }
      if (!is.null(this_object$`apexPercent`)) {
        self$`apexPercent` <- this_object$`apexPercent`
      }
      if (!is.null(this_object$`aucPercent`)) {
        self$`aucPercent` <- this_object$`aucPercent`
      }
      self
    },

    #' @description
    #' To JSON String
    #' 
    #' @param ... Parameters passed to `jsonlite::toJSON`
    #' @return Intensity in JSON format
    toJSONString = function(...) {
      simple <- self$toSimpleType()
      json <- jsonlite::toJSON(simple, auto_unbox = TRUE, digits = NA, null = 'null', ...)
      return(as.character(jsonlite::minify(json)))
    },

    #' @description
    #' Deserialize JSON string into an instance of Intensity
    #'
    #' @param input_json the JSON input
    #' @return the instance of Intensity
    fromJSONString = function(input_json) {
      this_object <- jsonlite::fromJSON(input_json)
      self$`apex` <- this_object$`apex`
      self$`auc` <- this_object$`auc`
      self$`apexPercent` <- this_object$`apexPercent`
      self$`aucPercent` <- this_object$`aucPercent`
      self
    },

    #' @description
    #' Validate JSON input with respect to Intensity and throw an exception if invalid
    #'
    #' @param input the JSON input
    validateJSON = function(input) {
      input_json <- jsonlite::fromJSON(input)
    },

    #' @description
    #' To string (JSON format)
    #'
    #' @return String representation of Intensity
    toString = function() {
      self$toJSONString()
    },

    #' @description
    #' Return true if the values in all fields are valid.
    #'
    #' @return true if the values in all fields are valid.
    isValid = function() {
      TRUE
    },

    #' @description
    #' Return a list of invalid fields (if any).
    #'
    #' @return A list of invalid fields (if any).
    getInvalidFields = function() {
      invalid_fields <- list()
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
# Intensity$unlock()
#
## Below is an example to define the print function
# Intensity$set("public", "print", function(...) {
#   print(jsonlite::prettify(self$toJSONString()))
#   invisible(self)
# })
## Uncomment below to lock the class to prevent modifications to the method or field
# Intensity$lock()

