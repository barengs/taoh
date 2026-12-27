import 'react-toastify/dist/ReactToastify.css';

import { ToastContainer as ReactToastifyContainer, toast } from 'react-toastify';

export { toast };

/**
 * Default Taoh toast notification container powered by `react-toastify`.
 */
export function ToastContainer() {
    return (
        <ReactToastifyContainer
            position="bottom-right"
            autoClose={3800}
            hideProgressBar={false}
            newestOnTop
            closeOnClick
            pauseOnHover
            theme="colored"
        />
    );
}
