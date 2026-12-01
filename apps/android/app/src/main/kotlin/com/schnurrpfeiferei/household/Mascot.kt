package com.schnurrpfeiferei.household

import android.provider.Settings
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.withFrameMillis
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import uniffi.householdcore.MascotMove
import uniffi.householdcore.MascotPaint
import uniffi.householdcore.MascotSegment
import uniffi.householdcore.mascotDurationMs
import uniffi.householdcore.mascotFrame
import uniffi.householdcore.mascotViewBox

/**
 * Knolle, the mascot: paints the core's frames. A move plays once and holds
 * still; with animations removed it holds still from the start. It is
 * decoration and has no semantics, so screen readers skip it.
 */
@Composable
fun Mascot(mascot: MascotMove, modifier: Modifier = Modifier) {
    val resolver = LocalContext.current.contentResolver
    val reduced = Settings.Global.getFloat(resolver, Settings.Global.ANIMATOR_DURATION_SCALE, 1f) == 0f
    val duration = remember(mascot) { mascotDurationMs(mascot).toLong() }
    var at by remember(mascot) { mutableLongStateOf(if (reduced) duration else 0L) }
    LaunchedEffect(mascot, reduced) {
        if (reduced) {
            at = duration
            return@LaunchedEffect
        }
        val start = withFrameMillis { it }
        while (at < duration) {
            at = (withFrameMillis { it } - start).coerceAtMost(duration)
        }
    }
    val shapes = remember(mascot, at) { mascotFrame(mascot, at.toUInt()) }
    val view = remember { mascotViewBox() }
    val inkSoft = Kiesel.palette.inkSoft
    Canvas(modifier.fillMaxWidth().height(240.dp)) {
        val (left, top, width, height) = view
        // The whole view, as large as it fits, in the middle.
        val scale = minOf(size.width / width, size.height / height)
        val dx = (size.width - width * scale) / 2
        val dy = (size.height - height * scale) / 2
        fun x(value: Float) = dx + (value - left) * scale
        fun y(value: Float) = dy + (value - top) * scale
        fun colour(paint: MascotPaint, opacity: Float) = when (paint) {
            is MascotPaint.Rgb -> Color(0xFF000000L or paint.value.toLong())
            is MascotPaint.InkSoft -> inkSoft
        }.copy(alpha = opacity)
        for (shape in shapes) {
            val path = Path()
            for (segment in shape.path) {
                when (segment) {
                    is MascotSegment.Move -> path.moveTo(x(segment.x), y(segment.y))
                    is MascotSegment.Line -> path.lineTo(x(segment.x), y(segment.y))
                    is MascotSegment.Curve -> path.cubicTo(
                        x(segment.x1),
                        y(segment.y1),
                        x(segment.x2),
                        y(segment.y2),
                        x(segment.x),
                        y(segment.y),
                    )
                    is MascotSegment.Close -> path.close()
                }
            }
            shape.fill?.let { drawPath(path, colour(it, shape.opacity)) }
            shape.stroke?.let {
                val line = Stroke(shape.width * scale, cap = StrokeCap.Round, join = StrokeJoin.Round)
                drawPath(path, colour(it, shape.opacity), style = line)
            }
        }
    }
}
