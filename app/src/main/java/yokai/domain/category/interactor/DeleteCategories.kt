package yokai.domain.category.interactor

import yokai.domain.category.CategoryRepository

class DeleteCategories(
    private val categoryRepository: CategoryRepository,
) {
//    suspend fun await(updates: List<Int>) =
    suspend fun awaitOne(id: Long) = categoryRepository.delete(id)
}
