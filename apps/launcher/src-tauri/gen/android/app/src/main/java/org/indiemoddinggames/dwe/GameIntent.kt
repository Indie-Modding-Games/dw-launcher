package org.indiemoddinggames.dwe

import android.content.Context
import android.content.Intent

fun playIntent(context: Context): Intent =
    Intent(Contract.ACTION_PLAY).addCategory(Intent.CATEGORY_DEFAULT).setPackage(context.packageName)
